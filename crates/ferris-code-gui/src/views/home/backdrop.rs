use bytemuck::{Pod, Zeroable};
use eframe::egui::{PaintCallbackInfo, Painter, Rect};
use eframe::egui_wgpu::{Callback, CallbackResources, CallbackTrait, ScreenDescriptor, wgpu};

use crate::ui::motion::frame_pacing;
use crate::ui::theme;

const SHADER: &str = include_str!("beach.wgsl");
const SKETCH: wgpu::TextureFormat = wgpu::TextureFormat::Rgba16Float;
const POINTS_PER_PIXEL: f32 = 2.0;
const LOOP_SECS: f64 = 3600.0;
const SAME_MOMENT: f32 = 0.8 / frame_pacing::QUIET;

#[repr(C)]
#[derive(Clone, Copy, PartialEq, Pod, Zeroable)]
struct Scene {
    canvas: [f32; 2],
    origin: [f32; 2],
    size: [f32; 2],
    time: f32,
    presence: f32,
    light: f32,
    hush: f32,
}

struct Beach {
    draw: wgpu::RenderPipeline,
    soften: wgpu::RenderPipeline,
    unveil: wgpu::RenderPipeline,
    scene: wgpu::Buffer,
    sampler: wgpu::Sampler,
    drawing: wgpu::BindGroup,
    sheets: Sheets,
    drawn: Option<Scene>,
}

struct Sheets {
    size: [u32; 2],
    sketch: Sheet,
    soft: Sheet,
}

struct Sheet {
    view: wgpu::TextureView,
    bindings: wgpu::BindGroup,
}

pub fn install(cc: &eframe::CreationContext<'_>) {
    if let Some(render) = cc.wgpu_render_state.as_ref() {
        let beach = Beach::new(&render.device, render.target_format);
        render.renderer.write().callback_resources.insert(beach);
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Look {
    pub presence: f32,
    pub hush: f32,
}

pub(super) fn paint(painter: &Painter, canvas: Rect, stage: Rect, time: f64, look: Look) {
    let scene = Scene {
        canvas: canvas.size().into(),
        origin: (stage.min - canvas.min).into(),
        size: stage.size().into(),
        time: (time % LOOP_SECS) as f32,
        presence: look.presence,
        light: theme::lightness(),
        hush: look.hush,
    };
    painter.add(Callback::new_paint_callback(canvas, scene));
}

impl Scene {
    fn sheet_size(&self) -> [u32; 2] {
        self.canvas
            .map(|side| (side / POINTS_PER_PIXEL).ceil().max(1.0) as u32)
    }

    fn looks_like(&self, drawn: &Self) -> bool {
        let then = Self {
            time: self.time,
            ..*drawn
        };
        *self == then && (self.time - drawn.time).abs() < SAME_MOMENT
    }
}

impl Beach {
    fn new(device: &wgpu::Device, screen: wgpu::TextureFormat) -> Self {
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("ferris-code beach"),
            source: wgpu::ShaderSource::Wgsl(SHADER.into()),
        });
        let draw = pipeline(device, &shader, "beach", SKETCH);
        let soften = pipeline(device, &shader, "soften", SKETCH);
        let unveil = pipeline(device, &shader, "unveil", screen);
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
        let sheet = |size, reader: &wgpu::RenderPipeline| {
            Sheet::new(device, reader, &scene, &sampler, size)
        };
        let sheets = Sheets {
            size: [1, 1],
            sketch: sheet([1, 1], &soften),
            soft: sheet([1, 1], &unveil),
        };
        Self {
            draw,
            soften,
            unveil,
            scene,
            sampler,
            drawing,
            sheets,
            drawn: None,
        }
    }

    fn resize(&mut self, device: &wgpu::Device, size: [u32; 2]) {
        if self.sheets.size == size {
            return;
        }
        let sheet = |reader| Sheet::new(device, reader, &self.scene, &self.sampler, size);
        self.sheets = Sheets {
            size,
            sketch: sheet(&self.soften),
            soft: sheet(&self.unveil),
        };
        self.drawn = None;
    }
}

impl Sheet {
    fn new(
        device: &wgpu::Device,
        reader: &wgpu::RenderPipeline,
        scene: &wgpu::Buffer,
        sampler: &wgpu::Sampler,
        size: [u32; 2],
    ) -> Self {
        let texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("beach sheet"),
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
            label: Some("beach sheet"),
            layout: &reader.get_bind_group_layout(0),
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
        Self { view, bindings }
    }

    fn fill(
        &self,
        encoder: &mut wgpu::CommandEncoder,
        pipeline: &wgpu::RenderPipeline,
        bindings: &wgpu::BindGroup,
    ) {
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("beach"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: &self.view,
                depth_slice: None,
                resolve_target: None,
                ops: Default::default(),
            })],
            ..Default::default()
        });
        pass.set_pipeline(pipeline);
        pass.set_bind_group(0, bindings, &[]);
        pass.draw(0..3, 0..1);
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
        beach.resize(device, self.sheet_size());
        if beach
            .drawn
            .as_ref()
            .is_some_and(|drawn| self.looks_like(drawn))
        {
            return Vec::new();
        }
        queue.write_buffer(&beach.scene, 0, bytemuck::bytes_of(self));
        let Sheets { sketch, soft, .. } = &beach.sheets;
        sketch.fill(encoder, &beach.draw, &beach.drawing);
        soft.fill(encoder, &beach.soften, &sketch.bindings);
        beach.drawn = Some(*self);
        Vec::new()
    }

    fn paint(
        &self,
        _info: PaintCallbackInfo,
        pass: &mut wgpu::RenderPass<'static>,
        resources: &CallbackResources,
    ) {
        if let Some(beach) = resources.get::<Beach>() {
            pass.set_pipeline(&beach.unveil);
            pass.set_bind_group(0, &beach.sheets.soft.bindings, &[]);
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

    #[test]
    fn it_is_drawn_again_only_when_it_would_look_different() {
        let scene = |time, presence| Scene {
            canvas: [1440.0, 960.0],
            origin: [280.0, 44.0],
            size: [1160.0, 916.0],
            time,
            presence,
            light: 0.0,
            hush: 0.0,
        };
        let drawn = scene(5.0, 1.0);
        assert!(scene(5.0 + 1.0 / 30.0, 1.0).looks_like(&drawn));
        assert!(!scene(5.0 + 2.0 / 30.0, 1.0).looks_like(&drawn));
        assert!(!scene(0.0, 1.0).looks_like(&drawn));
        assert!(!scene(5.0, 0.9).looks_like(&drawn));
        let wider = Scene {
            canvas: [1500.0, 960.0],
            ..drawn
        };
        assert!(!wider.looks_like(&drawn));
    }
}
