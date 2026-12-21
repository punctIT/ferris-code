#![windows_subsystem = "windows"]

mod anim;
mod app;
mod backend;
mod desktop;
mod icon;
mod icons;
mod mascot;
mod os;
mod pace;
mod single;
mod state;
mod store;
mod text;
mod theme;
mod tray;
mod views;
mod widgets;

use std::sync::Arc;

use eframe::egui_wgpu;

fn main() -> eframe::Result {
    let listener = match single::claim() {
        single::Instance::Second => return Ok(()),
        single::Instance::First(listener) => listener,
    };

    let mut viewport = eframe::egui::ViewportBuilder::default()
        .with_title("rust-code")
        .with_app_id("rust-code")
        .with_inner_size([1440.0, 960.0])
        .with_min_inner_size([900.0, 600.0])
        .with_decorations(cfg!(target_os = "macos"))
        .with_fullsize_content_view(true)
        .with_titlebar_shown(false)
        .with_title_shown(false)
        .with_transparent(true);
    if let Some(icon) = icon::ferris(256) {
        viewport = viewport.with_icon(Arc::new(icon));
    }

    let options = eframe::NativeOptions {
        viewport,
        wgpu_options: wgpu_options(),
        ..Default::default()
    };
    eframe::run_native(
        "rust-code",
        options,
        Box::new(move |cc| Ok(Box::new(app::RustCodeApp::new(cc, listener)))),
    )
}

fn wgpu_options() -> egui_wgpu::WgpuConfiguration {
    let mut config = egui_wgpu::WgpuConfiguration::default();
    if let egui_wgpu::WgpuSetup::CreateNew(setup) = &mut config.wgpu_setup {
        use egui_wgpu::wgpu;
        setup.instance_descriptor.flags = wgpu::InstanceFlags::default().with_env();
        #[cfg(windows)]
        setup_windows(&mut setup.instance_descriptor);
    }
    config
}

#[cfg(windows)]
fn setup_windows(instance: &mut egui_wgpu::wgpu::InstanceDescriptor) {
    use egui_wgpu::wgpu;
    instance.backends = wgpu::Backends::DX12;
    instance.backend_options.dx12.presentation_system = wgpu::Dx12SwapchainKind::DxgiFromVisual;
}
