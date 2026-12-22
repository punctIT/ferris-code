pub mod app_icon;
mod overlay;
pub mod single_instance;
pub mod tray;

#[cfg(not(windows))]
mod unsupported;
#[cfg(windows)]
#[allow(unsafe_code)]
mod windows;

use std::path::PathBuf;

use eframe::egui::{Pos2, Rect, Vec2, pos2, vec2};

#[cfg(not(windows))]
use unsupported as imp;
#[cfg(windows)]
use windows as imp;

pub use overlay::Overlay;

pub fn settings_dir() -> Option<PathBuf> {
    let folder = |name| std::env::var_os(name).map(PathBuf::from);
    let base = if cfg!(windows) {
        folder("APPDATA")
    } else if cfg!(target_os = "macos") {
        std::env::home_dir().map(|home| home.join("Library/Application Support"))
    } else {
        folder("XDG_CONFIG_HOME")
            .filter(|path| path.is_absolute())
            .or_else(|| std::env::home_dir().map(|home| home.join(".config")))
    };
    Some(base?.join("rust-code"))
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
