#[cfg(target_os = "linux")]
mod linux;
#[cfg(not(any(target_os = "windows", target_os = "linux")))]
mod missing;
#[cfg(target_os = "windows")]
#[allow(unsafe_code)]
mod windows;

use eframe::egui::{Pos2, Rect, Vec2, ViewportBuilder, pos2, vec2};

#[cfg(target_os = "linux")]
use linux as system;
#[cfg(not(any(target_os = "windows", target_os = "linux")))]
use missing as system;
#[cfg(target_os = "windows")]
use windows as system;

pub use system::Overlay;

pub fn floating(window: ViewportBuilder) -> ViewportBuilder {
    system::floating(window)
}

pub fn can_float() -> bool {
    system::can_float()
}

pub fn is_covered(title: &str) -> bool {
    system::is_covered(title)
}

pub fn let_others_take_focus() {
    system::let_others_take_focus();
}

pub fn refresh_rate() -> Option<f32> {
    system::refresh_rate()
}

pub fn cursor() -> Option<Pos2> {
    system::cursor()
}

pub fn on_screen(r: Rect) -> bool {
    system::on_screen(r)
}

pub fn primary_down() -> bool {
    system::primary_down()
}

pub fn work_area(fallback_size: Option<Vec2>) -> Rect {
    system::work_area().unwrap_or_else(|| {
        let size = fallback_size.unwrap_or(vec2(1920.0, 1080.0));
        Rect::from_min_max(pos2(0.0, 0.0), pos2(size.x, size.y - 48.0))
    })
}
