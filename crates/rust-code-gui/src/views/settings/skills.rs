use std::path::Path;

use eframe::egui::{
    Align, Frame, Label, Layout, Margin, Rect, RichText, Sense, Stroke, Ui, UiBuilder, pos2, vec2,
};

use common::{SkillInfo, SkillOrigin};

use crate::state::Action;
use crate::ui::icons::Icon;
use crate::ui::theme::{self, color};
use crate::ui::widgets::{self, IconButton};
use crate::views::ViewContext;
use crate::views::settings::controls::section;

const ROW: f32 = 58.0;
const EXAMPLE: &str = "\
---
description: Reviews my changes before a commit
---
Read the files I changed.
Look for bugs, unclear names and missing tests.
Start with the most important problem.";

pub(super) fn show(ui: &mut Ui, cx: &mut ViewContext<'_>) {
    words(
        ui,
        "Skills are instructions you write once and use again. Type / in a message to start one. The model can also open one by itself when it fits what you asked for.",
    );
    let store = cx.store;
    let folder = cx.state.folder(store);
    let skills = store.skills(folder);
    let name = folder.and_then(|folder| Path::new(folder).file_name());
    let project = name.map(|name| format!("in {}", name.to_string_lossy()));
    for (origin, title) in [
        (SkillOrigin::Project, project.as_deref()),
        (SkillOrigin::Personal, Some("in every project")),
    ] {
        let found: Vec<&SkillInfo> = skills.iter().filter(|s| s.origin == origin).collect();
        if let Some(title) = title.filter(|_| !found.is_empty()) {
            section(ui, title);
            for skill in found {
                row(ui, cx, skill);
            }
        }
    }
    section(ui, "add your own");
    ui.add_space(6.0);
    words(
        ui,
        "Make a folder with the name of the skill and put a file named SKILL.md in it:",
    );
    ui.add_space(6.0);
    example(ui);
    place(ui, ".agents/skills/review/SKILL.md", "for one project");
    place(ui, "~/.agents/skills/review/SKILL.md", "for every project");
    ui.add_space(8.0);
    words(
        ui,
        "Skills and commands you already have in .claude/skills and .claude/commands work too. Rules for the whole project belong in AGENTS.md or CLAUDE.md, which are read at every message.",
    );
}

fn words(ui: &mut Ui, text: &str) {
    let text = RichText::new(text).font(theme::sans(13.5));
    ui.add(Label::new(text.color(color::secondary())).wrap());
}

fn example(ui: &mut Ui) {
    Frame::new()
        .fill(color::code_bg())
        .stroke(Stroke::new(1.0, color::border()))
        .corner_radius(10)
        .inner_margin(Margin::symmetric(14, 10))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            let text = RichText::new(EXAMPLE).font(theme::mono(12.5));
            ui.add(Label::new(text.color(color::secondary())).wrap());
        });
    ui.add_space(6.0);
}

fn place(ui: &mut Ui, path: &str, what: &str) {
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 10.0;
        let path = RichText::new(path).font(theme::mono(12.5));
        ui.label(path.color(color::text()));
        let what = RichText::new(what).font(theme::sans(12.5));
        ui.label(what.color(color::muted()));
    });
}

fn row(ui: &mut Ui, cx: &mut ViewContext<'_>, skill: &SkillInfo) {
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), ROW), Sense::hover());
    let p = ui.painter().clone();
    let width = rect.width() - 48.0;
    let name = format!("/{}", skill.name);
    let name = widgets::truncated(&p, &name, theme::mono(13.5), color::text(), width * 0.6);
    let name_size = name.size();
    let top = rect.center().y - 20.0;
    p.galley(pos2(rect.left(), top), name, color::text());
    if let Some(hint) = &skill.hint {
        let left = name_size.x + 10.0;
        let hint = widgets::truncated(&p, hint, theme::mono(12.0), color::muted(), width - left);
        let at = pos2(rect.left() + left, top + 1.5);
        p.galley(at, hint, color::muted());
    }
    let about = &skill.description;
    let about = widgets::truncated(&p, about, theme::sans(12.5), color::muted(), width);
    let cut = about.elided;
    let at = pos2(rect.left(), top + name_size.y + 4.0);
    let about_rect = Rect::from_min_size(at, about.size());
    p.galley(at, about, color::muted());
    if cut {
        let hover = ui.interact(about_rect, ui.scope_id().with(&skill.file), Sense::hover());
        hover.on_hover_text(&skill.description);
    }
    let side = Rect::from_min_max(pos2(rect.right() - 40.0, rect.top()), rect.max);
    let builder = UiBuilder::new().max_rect(side);
    let mut side = ui.new_child(builder.layout(Layout::right_to_left(Align::Center)));
    let button = IconButton::new(Icon::Folder, "Show in folder").size(30.0, 15.0);
    if side.add(button).clicked()
        && let Some(folder) = Path::new(&skill.file).parent()
    {
        cx.act(Action::ShowFolder(folder.display().to_string()));
    }
    let across = rect.x_range();
    let line = Stroke::new(1.0, color::divider());
    p.hline(across, rect.bottom() - 0.5, line);
}
