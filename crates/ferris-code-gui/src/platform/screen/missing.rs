use eframe::egui::{Pos2, Rect, ViewportBuilder};

#[derive(Debug, Default)]
pub struct Overlay;

impl Overlay {
    pub fn keep(&mut self, _: &str) {}

    pub fn catch_at(&mut self, _: &[Rect]) {}

    pub fn move_to(&self, _: Pos2) -> bool {
        false
    }

    pub fn is_on_top_at(&self, _: Pos2) -> bool {
        false
    }

    pub fn click_through(&mut self, _: bool) -> bool {
        false
    }
}

pub fn floating(window: ViewportBuilder) -> ViewportBuilder {
    window.with_mouse_passthrough(true)
}

pub fn can_float() -> bool {
    true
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
