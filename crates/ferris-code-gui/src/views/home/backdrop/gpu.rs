use bytemuck::{Pod, Zeroable};
use eframe::egui::{Color32, PaintCallbackInfo, Painter, Rect};
use eframe::egui_wgpu::{Callback, CallbackResources, CallbackTrait, ScreenDescriptor, wgpu};

use crate::ui::motion::frame_pacing;
use crate::ui::theme::{self, color};
use crate::views::home::backdrop::Look;

const SHARED: &str = include_str!("shaders/shared.wgsl");
const BEACH: &str = include_str!("shaders/beach.wgsl");
const LIGHTS: &str = include_str!("shaders/lights.wgsl");
const SKETCH: wgpu::TextureFormat = wgpu::TextureFormat::Rgba16Float;
const POINTS_PER_PIXEL: f32 = 2.0;
const LOOP_SECS: f64 = 3600.0;
const SAME_MOMENT: f32 = 0.8 / frame_pacing::QUIET;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Play {
    Beach,
    Lights,
}

#[derive(Clone, Copy, PartialEq)]
struct Act {
    play: Play,
    scene: Scene,
}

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
    room: [f32; 2],
    ground: [f32; 4],
    accent: [f32; 4],
}

struct Theatre {
    beach: Painting,
    lights: Painting,
    soften: wgpu::RenderPipeline,
    unveil: wgpu::RenderPipeline,
    scene: wgpu::Buffer,
    sampler: wgpu::Sampler,
    sheets: Sheets,
    drawn: Option<Act>,
}

struct Painting {
    pipeline: wgpu::RenderPipeline,
    bindings: wgpu::BindGroup,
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
        let theatre = Theatre::new(&render.device, render.target_format);
        let mut renderer = render.renderer.write();
        renderer.callback_resources.insert(theatre);
    }
}

pub(super) fn paint(p: &Painter, play: Play, canvas: Rect, stage: Rect, time: f64, look: Look) {
    let scene = Scene {
        canvas: canvas.size().into(),
        origin: (stage.min - canvas.min).into(),
        size: stage.size().into(),
        time: (time % LOOP_SECS) as f32,
        presence: look.presence,
        light: theme::lightness(),
        hush: look.hush,
        room: [0.0; 2],
        ground: rgba(color::bg()),
        accent: rgba(color::accent()),
    };
    p.add(Callback::new_paint_callback(canvas, Act { play, scene }));
}

fn rgba(color: Color32) -> [f32; 4] {
    color.to_array().map(|part| f32::from(part) / 255.0)
}

impl Act {
    fn sheet_size(&self) -> [u32; 2] {
        let canvas = self.scene.canvas;
        canvas.map(|side| (side / POINTS_PER_PIXEL).ceil().max(1.0) as u32)
    }

    fn looks_like(&self, drawn: &Self) -> bool {
        let then = Scene {
            time: self.scene.time,
            ..drawn.scene
        };
        let passed = (self.scene.time - drawn.scene.time).abs();
        self.play == drawn.play && self.scene == then && passed < SAME_MOMENT
    }
}

impl Theatre {
    fn new(device: &wgpu::Device, screen: wgpu::TextureFormat) -> Self {
        let shader = |painting: &str| {
            device.create_shader_module(wgpu::ShaderModuleDescriptor {
                label: Some("ferris-code scenery"),
                source: wgpu::ShaderSource::Wgsl([SHARED, painting].concat().into()),
            })
        };
        let shared = shader("");
        let soften = pipeline(device, &shared, "soften", SKETCH);
        let unveil = pipeline(device, &shared, "unveil", screen);
        let scene = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("scenery scene"),
            size: size_of::<Scene>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("scenery sampler"),
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            ..Default::default()
        });
        let painting = |source, name| {
            let pipeline = pipeline(device, &shader(source), name, SKETCH);
            let bindings = device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("scenery painting"),
                layout: &pipeline.get_bind_group_layout(0),
                entries: &[wgpu::BindGroupEntry {
                    binding: 0,
                    resource: scene.as_entire_binding(),
                }],
            });
            Painting { pipeline, bindings }
        };
        let (beach, lights) = (painting(BEACH, "beach"), painting(LIGHTS, "lights"));
        let sheet = |size, reader: &wgpu::RenderPipeline| {
            Sheet::new(device, reader, &scene, &sampler, size)
        };
        let sheets = Sheets {
            size: [1, 1],
            sketch: sheet([1, 1], &soften),
            soft: sheet([1, 1], &unveil),
        };
        Self {
            beach,
            lights,
            soften,
            unveil,
            scene,
            sampler,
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
            label: Some("scenery sheet"),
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
            label: Some("scenery sheet"),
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
            label: Some("scenery"),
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

impl CallbackTrait for Act {
    fn prepare(
        &self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        _screen: &ScreenDescriptor,
        encoder: &mut wgpu::CommandEncoder,
        resources: &mut CallbackResources,
    ) -> Vec<wgpu::CommandBuffer> {
        let Some(theatre) = resources.get_mut::<Theatre>() else {
            return Vec::new();
        };
        theatre.resize(device, self.sheet_size());
        let drawn = theatre.drawn.as_ref();
        if drawn.is_some_and(|drawn| self.looks_like(drawn)) {
            return Vec::new();
        }
        queue.write_buffer(&theatre.scene, 0, bytemuck::bytes_of(&self.scene));
        let Sheets { sketch, soft, .. } = &theatre.sheets;
        let painting = match self.play {
            Play::Beach => &theatre.beach,
            Play::Lights => &theatre.lights,
        };
        sketch.fill(encoder, &painting.pipeline, &painting.bindings);
        soft.fill(encoder, &theatre.soften, &sketch.bindings);
        theatre.drawn = Some(*self);
        Vec::new()
    }

    fn paint(
        &self,
        _info: PaintCallbackInfo,
        pass: &mut wgpu::RenderPass<'static>,
        resources: &CallbackResources,
    ) {
        if let Some(theatre) = resources.get::<Theatre>() {
            pass.set_pipeline(&theatre.unveil);
            pass.set_bind_group(0, &theatre.sheets.soft.bindings, &[]);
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
    fn the_shaders_are_valid() {
        for painting in ["", BEACH, LIGHTS] {
            let source = [SHARED, painting].concat();
            let module = wgsl::parse_str(&source).unwrap_or_else(|e| panic!("{e:?}"));
            let mut validator = Validator::new(ValidationFlags::all(), Capabilities::empty());
            let info = validator.validate(&module);
            assert!(info.is_ok(), "{info:?}");
        }
    }

    #[test]
    fn it_is_drawn_again_only_when_it_would_look_different() {
        let scene = |time, presence| Act {
            play: Play::Beach,
            scene: Scene {
                canvas: [1440.0, 960.0],
                origin: [280.0, 44.0],
                size: [1160.0, 916.0],
                time,
                presence,
                ..Scene::zeroed()
            },
        };
        let drawn = scene(5.0, 1.0);
        assert!(scene(5.0 + 1.0 / 30.0, 1.0).looks_like(&drawn));
        assert!(!scene(5.0 + 2.0 / 30.0, 1.0).looks_like(&drawn));
        assert!(!scene(0.0, 1.0).looks_like(&drawn));
        assert!(!scene(5.0, 0.9).looks_like(&drawn));
        let mut wider = drawn;
        wider.scene.canvas = [1500.0, 960.0];
        assert!(!wider.looks_like(&drawn));
        let mut lights = drawn;
        lights.play = Play::Lights;
        assert!(!lights.looks_like(&drawn));
    }
}
