use eframe::NativeOptions;
use eframe::egui_wgpu::wgpu::{Adapter, InstanceDescriptor, Surface};

pub fn prepare_windows(_: &mut NativeOptions) {}

pub fn prepare_graphics(_: &mut InstanceDescriptor) {}

pub fn shows_through(_: &Adapter, _: Option<&Surface<'_>>) -> bool {
    true
}
