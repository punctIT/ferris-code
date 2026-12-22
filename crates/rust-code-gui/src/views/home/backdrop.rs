use bytemuck::{Pod, Zeroable};
use eframe::egui::{PaintCallbackInfo, Painter, Rect};
use eframe::egui_wgpu::{Callback, CallbackResources, CallbackTrait, ScreenDescriptor, wgpu};

use crate::ui::theme;

const SHADER: &str = include_str!("beach.wgsl");
const SKETCH: wgpu::TextureFormat = wgpu::TextureFormat::Rgba16Float;
const POINTS_PER_PIXEL: f32 = 2.0;
const LOOP_SECS: f64 = 3600.0;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Scene {
    canvas: [f32; 2],
    origin: [f32; 2],
    size: [f32; 2],
    time: f32,
    presence: f32,
    light: f32,
    unused: f32,
}

struct Beach {
    draw: wgpu::RenderPipeline,
    soften: wgpu::RenderPipeline,
    scene: wgpu::Buffer,
    sampler: wgpu::Sampler,
    drawing: wgpu::BindGroup,
    sketch: Sketch,
}

struct Sketch {
    size: [u32; 2],
    view: wgpu::TextureView,
    bindings: wgpu::BindGroup,
}

pub fn install(cc: &eframe::CreationContext<'_>) {
    if let Some(render) = cc.wgpu_render_state.as_ref() {
        let beach = Beach::new(&render.device, render.target_format);
        render.renderer.write().callback_resources.insert(beach);
    }
}

pub(super) fn paint(painter: &Painter, canvas: Rect, stage: Rect, time: f64, presence: f32) {
    let scene = Scene {
        canvas: canvas.size().into(),
        origin: (stage.min - canvas.min).into(),
        size: stage.size().into(),
        time: (time % LOOP_SECS) as f32,
        presence,
        light: theme::lightness(),
        unused: 0.0,
    };
    painter.add(Callback::new_paint_callback(canvas, scene));
}

impl Scene {
    fn sketch_size(&self) -> [u32; 2] {
        self.canvas
            .map(|side| (side / POINTS_PER_PIXEL).ceil().max(1.0) as u32)
    }
}

impl Beach {
    fn new(device: &wgpu::Device, screen: wgpu::TextureFormat) -> Self {
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("rust-code beach"),
            source: wgpu::ShaderSource::Wgsl(SHADER.into()),
        });
        let draw = pipeline(device, &shader, "beach", SKETCH);
        let soften = pipeline(device, &shader, "soften", screen);
        let scene = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("beach scene"),
            size: size_of::<Scene>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("beach sampler"),
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            ..Default::default()
        });
        let drawing = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("beach drawing"),
            layout: &draw.get_bind_group_layout(0),
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: scene.as_entire_binding(),
            }],
        });
        let sketch = Sketch::new(device, &soften, &scene, &sampler, [1, 1]);
        Self {
            draw,
            soften,
            scene,
            sampler,
            drawing,
            sketch,
        }
    }

    fn resize(&mut self, device: &wgpu::Device, size: [u32; 2]) {
        if self.sketch.size != size {
            self.sketch = Sketch::new(device, &self.soften, &self.scene, &self.sampler, size);
        }
    }
}

impl Sketch {
    fn new(
        device: &wgpu::Device,
        soften: &wgpu::RenderPipeline,
        scene: &wgpu::Buffer,
        sampler: &wgpu::Sampler,
        size: [u32; 2],
    ) -> Self {
        let texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("beach sketch"),
            size: wgpu::Extent3d {
                width: size[0],
                height: size[1],
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: SKETCH,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        });
        let view = texture.create_view(&Default::default());
        let bindings = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("beach softening"),
            layout: &soften.get_bind_group_layout(0),
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: scene.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::TextureView(&view),
                },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: wgpu::BindingResource::Sampler(sampler),
                },
            ],
        });
        Self {
            size,
            view,
            bindings,
        }
    }
}

fn pipeline(
    device: &wgpu::Device,
    shader: &wgpu::ShaderModule,
    fragment: &str,
    format: wgpu::TextureFormat,
) -> wgpu::RenderPipeline {
    device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some(fragment),
        layout: None,
        vertex: wgpu::VertexState {
            module: shader,
            entry_point: Some("corner"),
            compilation_options: Default::default(),
            buffers: &[],
        },
        primitive: Default::default(),
        depth_stencil: None,
        multisample: Default::default(),
        fragment: Some(wgpu::FragmentState {
            module: shader,
            entry_point: Some(fragment),
            compilation_options: Default::default(),
            targets: &[Some(format.into())],
        }),
        multiview_mask: None,
        cache: None,
    })
}

impl CallbackTrait for Scene {
    fn prepare(
        &self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        _screen: &ScreenDescriptor,
        encoder: &mut wgpu::CommandEncoder,
        resources: &mut CallbackResources,
    ) -> Vec<wgpu::CommandBuffer> {
        let Some(beach) = resources.get_mut::<Beach>() else {
            return Vec::new();
        };
        beach.resize(device, self.sketch_size());
        queue.write_buffer(&beach.scene, 0, bytemuck::bytes_of(self));
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("beach"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: &beach.sketch.view,
                depth_slice: None,
                resolve_target: None,
                ops: Default::default(),
            })],
            ..Default::default()
        });
        pass.set_pipeline(&beach.draw);
        pass.set_bind_group(0, &beach.drawing, &[]);
        pass.draw(0..3, 0..1);
        drop(pass);
        Vec::new()
    }

    fn paint(
        &self,
        _info: PaintCallbackInfo,
        pass: &mut wgpu::RenderPass<'static>,
        resources: &CallbackResources,
    ) {
        if let Some(beach) = resources.get::<Beach>() {
            pass.set_pipeline(&beach.soften);
            pass.set_bind_group(0, &beach.sketch.bindings, &[]);
            pass.draw(0..3, 0..1);
        }
    }
}

#[cfg(test)]
mod tests {
    use wgpu::naga::front::wgsl;
    use wgpu::naga::valid::{Capabilities, ValidationFlags, Validator};

    use super::*;

    #[test]
    fn the_beach_shader_is_valid() {
        let module = wgsl::parse_str(SHADER).unwrap_or_else(|e| panic!("{e:?}"));
        let mut validator = Validator::new(ValidationFlags::all(), Capabilities::empty());
        let info = validator.validate(&module);
        assert!(info.is_ok(), "{info:?}");
    }
}
