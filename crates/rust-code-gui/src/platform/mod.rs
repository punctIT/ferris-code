pub mod app_icon;
pub mod file_manager;
mod overlay;
pub mod service_process;
pub mod single_instance;
pub mod tray;
pub mod web;

#[cfg(not(windows))]
mod unsupported;
#[cfg(windows)]
#[allow(unsafe_code)]
mod windows;

use eframe::egui::{Pos2, Rect, Vec2, pos2, vec2};

#[cfg(not(windows))]
use unsupported as imp;
#[cfg(windows)]
use windows as imp;

pub use overlay::Overlay;

pub fn is_covered(title: &str) -> bool {
    imp::is_covered(title)
}

pub fn let_others_take_focus() {
    imp::let_others_take_focus();
}

pub fn refresh_rate() -> Option<f32> {
    imp::refresh_rate()
}

pub fn cursor() -> Option<Pos2> {
    imp::cursor()
}

pub fn on_screen(r: Rect) -> bool {
    imp::on_screen(r)
}

pub fn primary_down() -> bool {
    imp::primary_down()
}

pub fn work_area(fallback_size: Option<Vec2>) -> Rect {
    imp::work_area().unwrap_or_else(|| {
        let size = fallback_size.unwrap_or(vec2(1920.0, 1080.0));
        Rect::from_min_max(pos2(0.0, 0.0), pos2(size.x, size.y - 48.0))
    })
}
