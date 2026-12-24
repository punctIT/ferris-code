use eframe::egui::{Rect, Sense, Ui, pos2, vec2};

use crate::ui::text::selection::is_held;

const MOST_AT_ONCE: usize = 4000;

pub fn rows(
    ui: &mut Ui,
    count: usize,
    size: eframe::egui::Vec2,
    mut row: impl FnMut(&mut Ui, usize, Rect),
) {
    let whole = vec2(size.x, size.y * count as f32);
    let (whole, _) = ui.allocate_exact_size(whole, Sense::hover());
    let seen = ui.clip_rect().intersect(whole);
    let range = if is_held(ui.ctx()) && count <= MOST_AT_ONCE {
        0..count
    } else if seen.is_positive() {
        let first = ((seen.top() - whole.top()) / size.y).floor() as usize;
        let last = ((seen.bottom() - whole.top()) / size.y).ceil() as usize;
        first..last.min(count)
    } else {
        0..0
    };
    for i in range {
        let top = whole.top() + size.y * i as f32;
        row(ui, i, Rect::from_min_size(pos2(whole.left(), top), size));
    }
}
