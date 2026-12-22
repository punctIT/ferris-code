mod agents;
mod skills;

pub(super) use agents::show as agents;
pub(super) use skills::show as skills;

use std::path::Path;

use common::Origin;
use eframe::egui::{Align, Frame, Label, Layout, Margin, Rect, RichText, Sense};
use eframe::egui::{Stroke, Ui, UiBuilder, pos2, vec2};

use crate::state::Action;
use crate::ui::icons::Icon;
use crate::ui::theme::{self, color};
use crate::ui::widgets::{self, IconButton};
use crate::views::ViewContext;
use crate::views::settings::controls::section;

const ROW: f32 = 58.0;
const GAP: f32 = 16.0;

struct Row<'a> {
    name: &'a str,
    note: Option<&'a str>,
    description: &'a str,
    file: Option<&'a str>,
}

fn groups<T>(
    ui: &mut Ui,
    cx: &mut ViewContext<'_>,
    all: &[T],
    origin: impl Fn(&T) -> Origin,
    show: impl Fn(&mut Ui, &mut ViewContext<'_>, &T),
) {
    let folder = cx.state.folder(cx.store);
    let name = folder.and_then(|folder| Path::new(folder).file_name());
    let project = name.map(|name| format!("in {}", name.to_string_lossy()));
    for (of, title) in [
        (Origin::BuiltIn, Some("built in")),
        (Origin::Project, project.as_deref()),
        (Origin::Personal, Some("in every project")),
    ] {
        let mut found = all.iter().filter(|item| origin(item) == of).peekable();
        if let Some(title) = title.filter(|_| found.peek().is_some()) {
            section(ui, title);
            found.for_each(|item| show(ui, cx, item));
        }
    }
}

fn words(ui: &mut Ui, text: &str) {
    let text = RichText::new(text).font(theme::sans(13.5));
    ui.add(Label::new(text.color(color::secondary())).wrap());
}

fn example(ui: &mut Ui, text: &str) {
    Frame::new()
        .fill(color::code_bg())
        .stroke(Stroke::new(1.0, color::border()))
        .corner_radius(10)
        .inner_margin(Margin::symmetric(14, 10))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            let text = RichText::new(text).font(theme::mono(12.5));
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

fn row(
    ui: &mut Ui,
    cx: &mut ViewContext<'_>,
    row: &Row<'_>,
    control_width: f32,
    control: impl FnOnce(&mut Ui, &mut ViewContext<'_>),
) {
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), ROW), Sense::hover());
    let left = rect.right() - 40.0 - control_width;
    let side = Rect::from_min_max(pos2(left, rect.top()), rect.max);
    let p = ui.painter().clone();
    let width = side.left() - rect.left() - GAP;
    let name = theme::mono(13.5);
    let name = widgets::truncated(&p, row.name, name, color::text(), width * 0.6);
    let name_size = name.size();
    let top = rect.center().y - 20.0;
    p.galley(pos2(rect.left(), top), name, color::text());
    if let Some(note) = row.note {
        let left = name_size.x + 10.0;
        let note = widgets::truncated(&p, note, theme::mono(12.0), color::muted(), width - left);
        let at = pos2(rect.left() + left, top + 1.5);
        p.galley(at, note, color::muted());
    }
    let about = theme::sans(12.5);
    let about = widgets::truncated(&p, row.description, about, color::muted(), width);
    let cut = about.elided;
    let at = pos2(rect.left(), top + name_size.y + 4.0);
    let about_rect = Rect::from_min_size(at, about.size());
    p.galley(at, about, color::muted());
    if cut {
        let hover = ui.interact(about_rect, ui.scope_id().with(row.name), Sense::hover());
        hover.on_hover_text(row.description);
    }
    let builder = UiBuilder::new()
        .id_salt((row.name, row.file))
        .max_rect(side);
    let mut side = ui.new_child(builder.layout(Layout::right_to_left(Align::Center)));
    let folder = row.file.and_then(|file| Path::new(file).parent());
    if let Some(folder) = folder {
        let button = IconButton::new(Icon::Folder, "Show in folder").size(30.0, 15.0);
        if side.add(button).clicked() {
            cx.act(Action::ShowFolder(folder.display().to_string()));
        }
    } else {
        side.allocate_exact_size(vec2(30.0, 30.0), Sense::hover());
    }
    control(&mut side, cx);
    let line = Stroke::new(1.0, color::divider());
    p.hline(rect.x_range(), rect.bottom() - 0.5, line);
}
