use std::sync::Arc;

use eframe::egui_wgpu::wgpu::{self, DeviceType, PowerPreference};
use eframe::egui_wgpu::{WgpuConfiguration, WgpuSetup};

use crate::app::startup::system;

const MOST_BINDINGS: u32 = 10_000;

pub(super) fn wgpu_options() -> WgpuConfiguration {
    let mut config = WgpuConfiguration::default();
    if let WgpuSetup::CreateNew(setup) = &mut config.wgpu_setup {
        let wish = PowerPreference::from_env().unwrap_or(PowerPreference::LowPower);
        setup.instance_descriptor.flags = wgpu::InstanceFlags::default().with_env();
        setup.power_preference = wish;
        setup.native_adapter_selector = Some(Arc::new(move |cards, surface| {
            let shows =
                |card: &&wgpu::Adapter| surface.is_none_or(|s| card.is_surface_supported(s));
            let usable = cards.iter().filter(shows);
            let best = usable.min_by_key(|card| {
                let kind = card.get_info().device_type;
                let is_solid = !system::shows_through(card, surface);
                (kind == DeviceType::Cpu, is_solid, place(kind, wish))
            });
            best.cloned()
                .ok_or_else(|| "No graphics card can show the window.".into())
        }));
        let usual = setup.device_descriptor.clone();
        setup.device_descriptor = Arc::new(move |card| {
            let usual = usual(card);
            wgpu::DeviceDescriptor {
                memory_hints: wgpu::MemoryHints::MemoryUsage,
                required_limits: wgpu::Limits {
                    max_non_sampler_bindings: MOST_BINDINGS,
                    ..usual.required_limits
                },
                ..usual
            }
        });
        system::prepare_graphics(&mut setup.instance_descriptor);
    }
    config
}

fn place(card: DeviceType, wish: PowerPreference) -> u8 {
    match (card, wish) {
        (_, PowerPreference::None) => 0,
        (DeviceType::IntegratedGpu, PowerPreference::LowPower)
        | (DeviceType::DiscreteGpu, PowerPreference::HighPerformance) => 1,
        (DeviceType::IntegratedGpu | DeviceType::DiscreteGpu, _) => 2,
        (DeviceType::Other, _) => 3,
        (DeviceType::VirtualGpu, _) => 4,
        (DeviceType::Cpu, _) => 5,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_card_that_uses_less_comes_first_and_the_processor_last() {
        let kinds = [
            DeviceType::Cpu,
            DeviceType::DiscreteGpu,
            DeviceType::Other,
            DeviceType::IntegratedGpu,
            DeviceType::VirtualGpu,
        ];
        let best = |wish| kinds.into_iter().min_by_key(|kind| place(*kind, wish));
        let last = |wish| kinds.into_iter().max_by_key(|kind| place(*kind, wish));
        let low = PowerPreference::LowPower;
        assert_eq!(best(low), Some(DeviceType::IntegratedGpu));
        let high = PowerPreference::HighPerformance;
        assert_eq!(best(high), Some(DeviceType::DiscreteGpu));
        assert_eq!(best(PowerPreference::None), Some(DeviceType::Cpu));
        assert_eq!([last(low), last(high)], [Some(DeviceType::Cpu); 2]);
    }
}
