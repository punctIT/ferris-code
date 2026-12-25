use eframe::NativeOptions;
use eframe::egui_wgpu::wgpu::{Adapter, Backends, Dx12SwapchainKind, InstanceDescriptor, Surface};

pub fn prepare_windows(_: &mut NativeOptions) {}

pub fn prepare_graphics(instance: &mut InstanceDescriptor) {
    instance.backends = Backends::DX12;
    instance.backend_options.dx12.presentation_system = Dx12SwapchainKind::DxgiFromVisual;
}

pub fn shows_through(_: &Adapter, _: Option<&Surface<'_>>) -> bool {
    true
}
