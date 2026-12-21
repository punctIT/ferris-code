//! Desenarea 3D cu wgpu (renderer-ul implicit din eframe).
//!
//! Fiecare mascotă are textura ei: în `prepare` (înainte de pasul egui) desenăm Ferris în
//! textură, cu MSAA și adâncime proprii; apoi egui o afișează ca pe o imagine obișnuită,
//! așa că se taie corect la marginea panourilor și a scroll-ului.

use std::collections::HashMap;
use std::mem::size_of;
use std::num::NonZeroU64;
use std::sync::{Arc, Mutex};

use bytemuck::{Pod, Zeroable};
use eframe::egui::{self, Color32, Id, Rect, TextureId, pos2};
use eframe::egui_wgpu::{self, CallbackTrait, RenderState, wgpu};
use glam::Mat4;
use wgpu::util::DeviceExt;

use super::mesh::{self, MeshData, Vertex};
use super::rig::{CAM_EYE, MeshKind, Part, Scene};

const MSAA: u32 = 4;
/// Fără sRGB: egui citește texturile ca pe culori gamma, deci scriem direct culorile din design.
const COLOR: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;
const DEPTH: wgpu::TextureFormat = wgpu::TextureFormat::Depth32Float;
const MAX_PARTS: usize = 48;
const MAX_BLOBS: usize = 12;
/// Latura maximă a texturii, în pixeli.
const MAX_SIDE: f32 = 1400.0;
/// După câte frame-uri fără să fie desenată eliberăm textura unei mascote.
const STALE_PASSES: u64 = 120;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Globals {
    vp: [f32; 16],
    cam: [f32; 4],
    up: [f32; 4],
    misc: [f32; 4],
    blobs: [[f32; 4]; MAX_BLOBS],
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct DrawData {
    model: [f32; 16],
    n0: [f32; 4],
    n1: [f32; 4],
    n2: [f32; 4],
    col: [f32; 4],
    shade: [f32; 4],
    mat: [f32; 4],
    limb: [f32; 4],
    flags: [f32; 4],
}

impl DrawData {
    fn new(p: &Part) -> Self {
        let rgb1 = |c: [f32; 3]| [c[0], c[1], c[2], 1.0];
        Self {
            model: p.model.to_cols_array(),
            n0: p.normal.x_axis.extend(0.0).to_array(),
            n1: p.normal.y_axis.extend(0.0).to_array(),
            n2: p.normal.z_axis.extend(0.0).to_array(),
            col: rgb1(p.mat.col),
            shade: rgb1(p.mat.shade),
            mat: p.mat.m,
            limb: p.limb.unwrap_or([0.0; 4]),
            flags: [
                if p.limb.is_some() { 1.0 } else { 0.0 },
                p.bend,
                p.mat.decal,
                p.mat.spec2,
            ],
        }
    }
}

struct GpuMesh {
    vertices: wgpu::Buffer,
    indices: wgpu::Buffer,
    count: u32,
}

impl GpuMesh {
    fn new(device: &wgpu::Device, name: &str, data: &MeshData) -> Self {
        let vertices = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some(name),
            contents: bytemuck::cast_slice(&data.vertices),
            usage: wgpu::BufferUsages::VERTEX,
        });
        let indices = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some(name),
            contents: bytemuck::cast_slice(&data.indices),
            usage: wgpu::BufferUsages::INDEX,
        });
        Self {
            vertices,
            indices,
            count: data.indices.len() as u32,
        }
    }

    fn draw(&self, pass: &mut wgpu::RenderPass<'_>) {
        pass.set_vertex_buffer(0, self.vertices.slice(..));
        pass.set_index_buffer(self.indices.slice(..), wgpu::IndexFormat::Uint32);
        pass.draw_indexed(0..self.count, 0, 0..1);
    }
}

/// Ce e la fel pentru toate mascotele: shader-ele și formele.
struct Shared {
    toon: wgpu::RenderPipeline,
    ground: wgpu::RenderPipeline,
    globals_layout: wgpu::BindGroupLayout,
    draw_layout: wgpu::BindGroupLayout,
    shell: GpuMesh,
    sphere: GpuMesh,
    capsule: GpuMesh,
    ground_mesh: GpuMesh,
    /// Distanța dintre piese în bufferul de uniforme (aliniată cum cere placa video).
    stride: u64,
}

const ATTRIBUTES: [wgpu::VertexAttribute; 3] =
    wgpu::vertex_attr_array![0 => Float32x3, 1 => Float32x3, 2 => Float32];

fn uniform_layout(
    device: &wgpu::Device,
    label: &str,
    size: usize,
    dynamic: bool,
) -> wgpu::BindGroupLayout {
    device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: Some(label),
        entries: &[wgpu::BindGroupLayoutEntry {
            binding: 0,
            visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
            ty: wgpu::BindingType::Buffer {
                ty: wgpu::BufferBindingType::Uniform,
                has_dynamic_offset: dynamic,
                min_binding_size: NonZeroU64::new(size as u64),
            },
            count: None,
        }],
    })
}

impl Shared {
    fn new(device: &wgpu::Device) -> Self {
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("rust-code mascot"),
            source: wgpu::ShaderSource::Wgsl(include_str!("shader.wgsl").into()),
        });
        let globals_layout = uniform_layout(device, "mascot globals", size_of::<Globals>(), false);
        let draw_layout = uniform_layout(device, "mascot part", size_of::<DrawData>(), true);

        let pipeline = |label: &str,
                        layouts: &[Option<&wgpu::BindGroupLayout>],
                        vs: &str,
                        fs: &str,
                        depth_write: bool,
                        blend: Option<wgpu::BlendState>| {
            let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
                label: Some(label),
                bind_group_layouts: layouts,
                immediate_size: 0,
            });
            device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some(label),
                layout: Some(&layout),
                vertex: wgpu::VertexState {
                    module: &shader,
                    entry_point: Some(vs),
                    compilation_options: Default::default(),
                    buffers: &[Some(wgpu::VertexBufferLayout {
                        array_stride: size_of::<Vertex>() as u64,
                        step_mode: wgpu::VertexStepMode::Vertex,
                        attributes: &ATTRIBUTES,
                    })],
                },
                primitive: wgpu::PrimitiveState {
                    cull_mode: None,
                    ..Default::default()
                },
                depth_stencil: Some(wgpu::DepthStencilState {
                    format: DEPTH,
                    depth_write_enabled: Some(depth_write),
                    depth_compare: Some(if depth_write {
                        wgpu::CompareFunction::Less
                    } else {
                        wgpu::CompareFunction::Always
                    }),
                    stencil: Default::default(),
                    bias: Default::default(),
                }),
                multisample: wgpu::MultisampleState {
                    count: MSAA,
                    mask: !0,
                    alpha_to_coverage_enabled: false,
                },
                fragment: Some(wgpu::FragmentState {
                    module: &shader,
                    entry_point: Some(fs),
                    compilation_options: Default::default(),
                    targets: &[Some(wgpu::ColorTargetState {
                        format: COLOR,
                        blend,
                        write_mask: wgpu::ColorWrites::ALL,
                    })],
                }),
                multiview_mask: None,
                cache: None,
            })
        };
        let toon = pipeline(
            "mascot toon",
            &[Some(&globals_layout), Some(&draw_layout)],
            "vs_toon",
            "fs_toon",
            true,
            None,
        );
        let ground = pipeline(
            "mascot shadows",
            &[Some(&globals_layout)],
            "vs_ground",
            "fs_ground",
            false,
            Some(wgpu::BlendState::PREMULTIPLIED_ALPHA_BLENDING),
        );

        let align = u64::from(device.limits().min_uniform_buffer_offset_alignment);
        let stride = (size_of::<DrawData>() as u64).div_ceil(align) * align;
        Self {
            toon,
            ground,
            globals_layout,
            draw_layout,
            shell: GpuMesh::new(device, "mascot shell", &mesh::shell()),
            sphere: GpuMesh::new(device, "mascot sphere", &mesh::sphere(40, 28)),
            capsule: GpuMesh::new(device, "mascot capsule", &mesh::capsule(22, 8, 6)),
            ground_mesh: GpuMesh::new(device, "mascot ground", &mesh::ground()),
            stride,
        }
    }

    fn mesh(&self, kind: MeshKind) -> &GpuMesh {
        match kind {
            MeshKind::Shell => &self.shell,
            MeshKind::Sphere => &self.sphere,
            MeshKind::Capsule => &self.capsule,
        }
    }
}

/// Textura și bufferele unei mascote.
struct Target {
    size: [u32; 2],
    color: wgpu::TextureView,
    depth: wgpu::TextureView,
    resolve: wgpu::TextureView,
    globals: wgpu::Buffer,
    draws: wgpu::Buffer,
    globals_bg: wgpu::BindGroup,
    draws_bg: wgpu::BindGroup,
}

impl Target {
    fn new(device: &wgpu::Device, shared: &Shared, size: [u32; 2]) -> Self {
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

struct Instance {
    target: Arc<Target>,
    texture: TextureId,
    last_pass: u64,
}

/// Ținut în memoria egui, ca să ajungă la orice widget.
struct Runtime {
    render_state: RenderState,
    shared: Arc<Shared>,
    instances: Mutex<HashMap<Id, Instance>>,
}

fn runtime_id() -> Id {
    Id::unique("rust-code-mascot-gpu")
}

/// Pregătește desenarea 3D. Întoarce `false` dacă nu rulăm pe wgpu.
pub fn install(cc: &eframe::CreationContext<'_>) -> bool {
    let Some(rs) = cc.wgpu_render_state.as_ref() else {
        return false;
    };
    let runtime = Arc::new(Runtime {
        render_state: rs.clone(),
        shared: Arc::new(Shared::new(&rs.device)),
        instances: Mutex::new(HashMap::new()),
    });
    cc.egui_ctx
        .data_mut(|d| d.insert_temp(runtime_id(), runtime));
    true
}

impl Runtime {
    /// Textura mascotei `id`, de mărimea cerută (o face sau o refolosește).
    fn target(&self, id: Id, size: [u32; 2], pass: u64) -> (Arc<Target>, TextureId) {
        let device = &self.render_state.device;
        let mut map = self
            .instances
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);

        let stale: Vec<Id> = map
            .iter()
            .filter(|(_, i)| i.last_pass + STALE_PASSES < pass)
            .map(|(k, _)| *k)
            .collect();
        if !stale.is_empty() {
            let mut renderer = self.render_state.renderer.write();
            for k in stale {
                if let Some(inst) = map.remove(&k) {
                    renderer.free_texture(&inst.texture);
                }
            }
        }

        if let Some(inst) = map.get_mut(&id) {
            inst.last_pass = pass;
            if inst.target.size != size {
                let target = Arc::new(Target::new(device, &self.shared, size));
                self.render_state
                    .renderer
                    .write()
                    .update_egui_texture_from_wgpu_texture(
                        device,
                        &target.resolve,
                        wgpu::FilterMode::Linear,
                        inst.texture,
                    );
                inst.target = target;
            }
            return (inst.target.clone(), inst.texture);
        }

        let target = Arc::new(Target::new(device, &self.shared, size));
        let texture = self.render_state.renderer.write().register_native_texture(
            device,
            &target.resolve,
            wgpu::FilterMode::Linear,
        );
        map.insert(
            id,
            Instance {
                target: target.clone(),
                texture,
                last_pass: pass,
            },
        );
        (target, texture)
    }
}

/// Desenează scena în `stage`. Întoarce `false` dacă nu avem GPU (atunci nu desenează nimic).
pub fn draw(ui: &egui::Ui, id: Id, stage: Rect, scene: &Scene, mouth: f32, vp: Mat4) -> bool {
    let ctx = ui.ctx();
    let Some(runtime) = ctx.data(|d| d.get_temp::<Arc<Runtime>>(runtime_id())) else {
        return false;
    };
    let ppp = ctx.pixels_per_point();
    let mut px = stage.size() * ppp;
    let cap = MAX_SIDE / px.x.max(px.y);
    if cap < 1.0 {
        px *= cap;
    }
    let size = [px.x.round().max(1.0) as u32, px.y.round().max(1.0) as u32];
    let (target, texture) = runtime.target(id, size, ctx.cumulative_pass_nr());

    let mut blobs = [[0.0; 4]; MAX_BLOBS];
    for (slot, b) in blobs.iter_mut().zip(&scene.blobs) {
        *slot = *b;
    }
    let globals = Globals {
        vp: vp.to_cols_array(),
        cam: CAM_EYE.extend(1.0).to_array(),
        up: scene.up.extend(0.0).to_array(),
        misc: [mouth, scene.blobs.len().min(MAX_BLOBS) as f32, 0.0, 0.0],
        blobs,
    };
    let parts = scene
        .parts
        .iter()
        .take(MAX_PARTS)
        .map(|p| (p.mesh, DrawData::new(p)))
        .collect();

    let painter = ui.painter();
    painter.add(egui_wgpu::Callback::new_paint_callback(
        stage,
        Paint {
            shared: runtime.shared.clone(),
            target,
            globals,
            parts,
        },
    ));
    painter.image(
        texture,
        stage,
        Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)),
        Color32::WHITE,
    );
    true
}

/// Ce trimitem la placa video pentru un frame al unei mascote.
struct Paint {
    shared: Arc<Shared>,
    target: Arc<Target>,
    globals: Globals,
    parts: Vec<(MeshKind, DrawData)>,
}

impl CallbackTrait for Paint {
    fn prepare(
        &self,
        _device: &wgpu::Device,
        queue: &wgpu::Queue,
        _screen: &egui_wgpu::ScreenDescriptor,
        encoder: &mut wgpu::CommandEncoder,
        _resources: &mut egui_wgpu::CallbackResources,
    ) -> Vec<wgpu::CommandBuffer> {
        let (t, s) = (&self.target, &self.shared);
        queue.write_buffer(&t.globals, 0, bytemuck::bytes_of(&self.globals));
        let stride = s.stride as usize;
        let mut bytes = vec![0u8; stride * self.parts.len().max(1)];
        for (i, (_, data)) in self.parts.iter().enumerate() {
            bytes[i * stride..i * stride + size_of::<DrawData>()]
                .copy_from_slice(bytemuck::bytes_of(data));
        }
        queue.write_buffer(&t.draws, 0, &bytes);

        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("rust-code mascot"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: &t.color,
                depth_slice: None,
                resolve_target: Some(&t.resolve),
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT),
                    store: wgpu::StoreOp::Discard,
                },
            })],
            depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                view: &t.depth,
                depth_ops: Some(wgpu::Operations {
                    load: wgpu::LoadOp::Clear(1.0),
                    store: wgpu::StoreOp::Discard,
                }),
                stencil_ops: None,
            }),
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        });
        pass.set_bind_group(0, &t.globals_bg, &[]);
        pass.set_pipeline(&s.ground);
        s.ground_mesh.draw(&mut pass);
        pass.set_pipeline(&s.toon);
        for (i, (kind, _)) in self.parts.iter().enumerate() {
            pass.set_bind_group(1, &t.draws_bg, &[(i * stride) as u32]);
            s.mesh(*kind).draw(&mut pass);
        }
        drop(pass);
        Vec::new()
    }

    fn paint(
        &self,
        _info: egui::PaintCallbackInfo,
        _render_pass: &mut wgpu::RenderPass<'static>,
        _resources: &egui_wgpu::CallbackResources,
    ) {
        // nimic: imaginea e desenată de egui, din textura pregătită mai sus
    }
}
