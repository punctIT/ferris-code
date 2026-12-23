use eframe::egui::{Margin, Pos2, Rect, Sense, Ui, Vec2, vec2};

use common::Workspace;

use crate::ui::icons::{self, Icon};
use crate::ui::surfaces::glass::inset;
use crate::ui::theme::{self, color};
use crate::ui::widgets::{self, Button};
use crate::views::popups::dialogs::{Choice, answers, heading, meaning};

const FOLDER: f32 = 40.0;
const ABILITY: f32 = 30.0;

const ABILITIES: [(Icon, &str, &str); 3] = [
    (Icon::Eye, "Read its files", "by itself"),
    (Icon::Pencil, "Change its files", "asks you first"),
    (Icon::Terminal, "Run commands in it", "asks you first"),
];

const ADVICE: &str = "Trust it only if you know where its files come from.";

pub(super) fn ask(ui: &mut Ui, workspace: &Workspace) -> Option<Choice> {
    let tint = color::accent_text();
    heading(ui, Icon::Shield, tint, "Do you trust this folder?");
    ui.add_space(6.0);
    meaning(ui, ADVICE);
    ui.add_space(20.0);
    inset().inner_margin(Margin::same(12)).show(ui, |ui| {
        ui.set_width(ui.available_width());
        folder(ui, workspace);
    });
    ui.add_space(16.0);
    for (icon, what, how) in ABILITIES {
        ability(ui, icon, what, how);
    }
    answers(ui, |ui, size| {
        Button::accent("Trust folder").size(size).show(ui).clicked()
    })
}

fn folder(ui: &mut Ui, workspace: &Workspace) {
    let size = vec2(ui.available_width(), FOLDER);
    let (rect, shown) = ui.allocate_exact_size(size, Sense::hover());
    let p = ui.painter();
    let badge = Rect::from_min_size(rect.min, Vec2::splat(FOLDER));
    let tint = color::accent_text();
    p.rect_filled(badge, 10, tint.gamma_multiply(0.16));
    icons::paint(p, badge.shrink(11.0), Icon::Folder, tint);
    let left = badge.right() + 12.0;
    let room = rect.right() - left;
    let name = workspace.short_name();
    let name = name.trim_end_matches('/');
    let name = widgets::truncated(p, name, theme::medium(14.5), color::text(), room);
    p.galley(Pos2::new(left, rect.top() + 1.0), name, color::text());
    let at = ends_of(&workspace.folder, room, |text| {
        let galley = p.layout_no_wrap(text.to_owned(), theme::mono(11.5), color::secondary());
        galley.size().x
    });
    let at = p.layout_no_wrap(at, theme::mono(11.5), color::secondary());
    let top = rect.bottom() - at.size().y - 2.0;
    p.galley(Pos2::new(left, top), at, color::secondary());
    shown.on_hover_text(&workspace.folder);
}

fn ends_of(path: &str, room: f32, width: impl Fn(&str) -> f32) -> String {
    if width(path) <= room {
        return path.to_owned();
    }
    let parts: Vec<&str> = path.split(['/', '\\']).collect();
    let line = if path.contains('\\') { "\\" } else { "/" };
    let shorter = (1..parts.len()).map(|from| format!("…{line}{}", parts[from..].join(line)));
    let last = shorter.clone().next_back().unwrap_or_default();
    let mut fitting = shorter.filter(|text| width(text) <= room);
    fitting.next().unwrap_or(last)
}

fn ability(ui: &mut Ui, icon: Icon, what: &str, how: &str) {
    let row = vec2(ui.available_width(), ABILITY);
    let (rect, _) = ui.allocate_exact_size(row, Sense::hover());
    let p = ui.painter();
    let mark = Rect::from_center_size(
        Pos2::new(rect.left() + 32.0, rect.center().y),
        Vec2::splat(16.0),
    );
    icons::paint(p, mark, icon, color::secondary());
    let text = |text: &str, tint| p.layout_no_wrap(text.to_owned(), theme::sans(13.5), tint);
    let what = text(what, color::text());
    let how = text(how, color::secondary());
    let top = |height: f32| rect.center().y - height / 2.0;
    let right = Pos2::new(rect.right() - 12.0 - how.size().x, top(how.size().y));
    p.galley(right, how, color::secondary());
    let left = Pos2::new(rect.left() + 64.0, top(what.size().y));
    p.galley(left, what, color::text());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_long_path_keeps_its_end() {
        let width = |text: &str| text.chars().count() as f32;
        let path = r"C:\Users\me\Desktop\projects\my-website";
        assert_eq!(ends_of(path, 80.0, width), path);
        assert_eq!(ends_of(path, 24.0, width), r"…\projects\my-website");
        assert_eq!(ends_of(path, 3.0, width), r"…\my-website");
        assert_eq!(ends_of("/home/me/app", 9.0, width), "…/me/app");
    }
}
