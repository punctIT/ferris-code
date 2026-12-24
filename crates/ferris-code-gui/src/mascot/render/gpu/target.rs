use std::mem::size_of;
use std::num::NonZeroU64;

use eframe::egui_wgpu::wgpu;

use crate::mascot::render::gpu::pipeline::{DrawData, Globals, MAX_PARTS, Shared};

pub(in crate::mascot::render) const MSAA: u32 = 4;
pub(in crate::mascot::render) const COLOR: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;
pub(in crate::mascot::render) const DEPTH: wgpu::TextureFormat = wgpu::TextureFormat::Depth32Float;

pub(in crate::mascot::render) struct Target {
    pub(in crate::mascot::render) size: [u32; 2],
    pub(in crate::mascot::render) color: wgpu::TextureView,
    pub(in crate::mascot::render) depth: wgpu::TextureView,
    pub(in crate::mascot::render) resolve: wgpu::TextureView,
    pub(in crate::mascot::render) globals: wgpu::Buffer,
    pub(in crate::mascot::render) draws: wgpu::Buffer,
    pub(in crate::mascot::render) globals_bg: wgpu::BindGroup,
    pub(in crate::mascot::render) draws_bg: wgpu::BindGroup,
}

impl Target {
    pub(in crate::mascot::render) fn new(
        device: &wgpu::Device,
        shared: &Shared,
        size: [u32; 2],
    ) -> Self {
        let texture = |label: &str, format, samples, usage| {
            device
                .create_texture(&wgpu::TextureDescriptor {
                    label: Some(label),
                    size: wgpu::Extent3d {
                        width: size[0],
                        height: size[1],
                        depth_or_array_layers: 1,
                    },
                    mip_level_count: 1,
                    sample_count: samples,
                    dimension: wgpu::TextureDimension::D2,
                    format,
                    usage,
                    view_formats: &[],
                })
                .create_view(&Default::default())
        };
        let attach = wgpu::TextureUsages::RENDER_ATTACHMENT;
        let globals = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("mascot globals"),
            size: size_of::<Globals>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let draws = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("mascot parts"),
            size: shared.stride * MAX_PARTS as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let globals_bg = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("mascot globals"),
            layout: &shared.globals_layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: globals.as_entire_binding(),
            }],
        });
        let draws_bg = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("mascot parts"),
            layout: &shared.draw_layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: wgpu::BindingResource::Buffer(wgpu::BufferBinding {
                    buffer: &draws,
                    offset: 0,
                    size: NonZeroU64::new(size_of::<DrawData>() as u64),
                }),
            }],
        });
        Self {
            size,
            color: texture("mascot msaa", COLOR, MSAA, attach),
            depth: texture("mascot depth", DEPTH, MSAA, attach),
            resolve: texture(
                "mascot",
                COLOR,
                1,
                attach | wgpu::TextureUsages::TEXTURE_BINDING,
            ),
            globals,
            draws,
            globals_bg,
            draws_bg,
        }
    }
}
