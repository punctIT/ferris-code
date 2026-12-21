//! rust-code GUI (egui / eframe).
//!
//! - `app`: panourile și acțiunile
//! - `views`: ecranele (sidebar, conversație, composer, panoul din dreapta, setări)
//! - `store` / `state`: datele de la backend și starea interfeței
//! - `backend`: legătura cu service-ul (acum un mock)
//! - `mascot`: Ferris 3D, desenat cu wgpu
//! - `theme`, `icons`, `widgets`, `text`: stilul și piesele mici

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod anim;
mod app;
mod backend;
mod icons;
mod mascot;
mod state;
mod store;
mod text;
mod theme;
mod views;
mod widgets;

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_title("rust-code")
            .with_inner_size([1440.0, 960.0])
            .with_min_inner_size([900.0, 600.0])
            // fără bara de la sistem: bara de sus e desenată de aplicație (views::titlebar)
            .with_decorations(cfg!(target_os = "macos"))
            .with_fullsize_content_view(true)
            .with_titlebar_shown(false)
            .with_title_shown(false),
        ..Default::default()
    };
    eframe::run_native(
        "rust-code",
        options,
        Box::new(|cc| Ok(Box::new(app::RustCodeApp::new(cc)))),
    )
}
