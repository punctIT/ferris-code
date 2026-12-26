use std::env;

use eframe::NativeOptions;
use eframe::egui_wgpu::wgpu::{Adapter, CompositeAlphaMode, InstanceDescriptor, Surface};
use winit::platform::x11::EventLoopBuilderExtX11;

const STAY_IN_WAYLAND: &str = "FERRIS_CODE_WAYLAND";

pub fn prepare_windows(options: &mut NativeOptions) {
    if env::var_os(STAY_IN_WAYLAND).is_none() && x11rb::connect(None).is_ok() {
        options.event_loop_builder = Some(Box::new(|builder| {
            builder.with_x11();
        }));
    }
}

pub fn prepare_graphics(_: &mut InstanceDescriptor) {}

pub fn shows_through(card: &Adapter, surface: Option<&Surface<'_>>) -> bool {
    surface.is_none_or(|surface| {
        let modes = surface.get_capabilities(card).alpha_modes;
        modes.contains(&CompositeAlphaMode::PreMultiplied)
            || modes.contains(&CompositeAlphaMode::PostMultiplied)
    })
}
