use eframe::egui::{Pos2, Rect, Sense, Ui, Vec2, vec2};

use crate::ui::icons::{self, Icon};
use crate::ui::theme::{self, color};

const ROW: f32 = 30.0;

pub(in crate::views::popups::dialogs) fn ability(ui: &mut Ui, icon: Icon, what: &str, how: &str) {
    let row = vec2(ui.available_width(), ROW);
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
