mod graphics;
pub(super) mod settings_file;
mod system;

use std::sync::Arc;

use eframe::NativeOptions;
use eframe::egui::ViewportBuilder;

use crate::app::FerrisCodeApp;
use crate::platform::desktop::app_icon;
use crate::platform::process::single_instance::Listener;

pub(super) const APP_NAME: &str = "ferris-code";

pub fn run(listener: Option<Listener>) -> eframe::Result {
    let mut options = NativeOptions {
        viewport: viewport(),
        wgpu_options: graphics::wgpu_options(),
        ..Default::default()
    };
    system::prepare_windows(&mut options);
    eframe::run_native(
        APP_NAME,
        options,
        Box::new(move |cc| Ok(Box::new(FerrisCodeApp::new(cc, listener)))),
    )
}

fn viewport() -> ViewportBuilder {
    let viewport = ViewportBuilder::default()
        .with_title(APP_NAME)
        .with_app_id(APP_NAME)
        .with_inner_size([1440.0, 960.0])
        .with_min_inner_size([900.0, 600.0])
        .with_decorations(cfg!(target_os = "macos"))
        .with_fullsize_content_view(true)
        .with_titlebar_shown(false)
        .with_title_shown(false)
        .with_transparent(true);
    match app_icon::of_size(128) {
        Some(icon) => viewport.with_icon(Arc::new(icon)),
        None => viewport,
    }
}
