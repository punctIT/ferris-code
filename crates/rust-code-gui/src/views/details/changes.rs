use eframe::egui::{Pos2, Rect, Ui, Vec2};

use common::FileChange;

use crate::state::store::OpenSession;
use crate::state::{Action, PreviewKind};
use crate::ui::icons::{self, Icon};
use crate::ui::theme::{self, color};
use crate::ui::widgets;
use crate::views::ViewContext;
use crate::views::details::{Section, section_header, value_colored};

pub(super) fn changes(ui: &mut Ui, cx: &mut ViewContext<'_>, open: &OpenSession) {
    let changes = &open.details.changes;
    let note = match changes.len() {
        0 => "none yet".to_owned(),
        1 => "1 file".to_owned(),
        n => format!("{n} files"),
    };
    section_header(ui, "Changes", &note);
    let section = Section::new("changes", open.summary.id, changes.len());
    for file in &changes[..section.shown(ui)] {
        row(ui, cx, file);
    }
    section.more(ui);
}

fn row(ui: &mut Ui, cx: &mut ViewContext<'_>, file: &FileChange) {
    let row = widgets::row(ui, 36.0, &file.path, |p, rect, _| {
        let middle = rect.center().y;
        let mark = Pos2::new(rect.left() + 8.0 + 7.5, middle);
        let mark = Rect::from_center_size(mark, Vec2::splat(15.0));
        icons::paint(p, mark, Icon::FileCode, color::muted());
        let mut right = rect.right() - 8.0;
        if file.removed > 0 {
            let removed = format!("-{}", file.removed);
            right = value_colored(p, right, middle, &removed, color::red()) - 6.0;
        }
        let added = format!("+{}", file.added);
        right = value_colored(p, right, middle, &added, color::green());
        let left = mark.right() + 10.0;
        let font = theme::mono(12.5);
        let path = widgets::truncated(p, &file.path, font, color::text(), right - 10.0 - left);
        let at = Pos2::new(left, middle - path.size().y / 2.0);
        p.galley(at, path, color::text());
    });
    if row.on_hover_text("Open in preview").clicked() {
        cx.act(Action::OpenPreview(PreviewKind::File(file.path.clone())));
    }
}
