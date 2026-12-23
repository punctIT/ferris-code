use eframe::egui::{Pos2, Rect};

use crate::platform::screen::overlay::Overlay;

pub fn keep_overlay(_: &mut Overlay, _: &str) {}

pub fn move_overlay(_: &Overlay, _: Pos2) -> bool {
    false
}

pub fn is_on_top_at(_: &Overlay, _: Pos2) -> bool {
    false
}

pub fn apply_click_through(_: &Overlay) -> bool {
    false
}

pub fn on_screen(_: Rect) -> bool {
    true
}

pub fn is_covered(_: &str) -> bool {
    false
}

pub fn let_others_take_focus() {}

pub fn refresh_rate() -> Option<f32> {
    None
}

pub fn cursor() -> Option<Pos2> {
    None
}

pub fn primary_down() -> bool {
    false
}

pub fn work_area() -> Option<Rect> {
    None
}
