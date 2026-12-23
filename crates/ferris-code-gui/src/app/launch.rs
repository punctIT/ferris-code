use std::sync::Arc;

use eframe::NativeOptions;
use eframe::egui::ViewportBuilder;
use eframe::egui_wgpu::{WgpuConfiguration, WgpuSetup, wgpu};

use crate::app::FerrisCodeApp;
use crate::platform::desktop::app_icon;
use crate::platform::process::single_instance::Listener;

pub(super) const APP_NAME: &str = "ferris-code";

pub fn run(listener: Option<Listener>) -> eframe::Result {
    let options = NativeOptions {
        viewport: viewport(),
        wgpu_options: wgpu_options(),
        ..Default::default()
    };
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

fn wgpu_options() -> WgpuConfiguration {
    let mut config = WgpuConfiguration::default();
    if let WgpuSetup::CreateNew(setup) = &mut config.wgpu_setup {
        setup.instance_descriptor.flags = wgpu::InstanceFlags::default().with_env();
        setup.power_preference =
            wgpu::PowerPreference::from_env().unwrap_or(wgpu::PowerPreference::LowPower);
        let usual = setup.device_descriptor.clone();
        setup.device_descriptor = Arc::new(move |adapter| wgpu::DeviceDescriptor {
            memory_hints: wgpu::MemoryHints::MemoryUsage,
            ..usual(adapter)
        });
        #[cfg(windows)]
        present_with_transparency(&mut setup.instance_descriptor);
    }
    config
}

#[cfg(windows)]
fn present_with_transparency(instance: &mut wgpu::InstanceDescriptor) {
    instance.backends = wgpu::Backends::DX12;
    instance.backend_options.dx12.presentation_system = wgpu::Dx12SwapchainKind::DxgiFromVisual;
}
