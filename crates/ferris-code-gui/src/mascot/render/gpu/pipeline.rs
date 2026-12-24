use std::mem::size_of;
use std::num::NonZeroU64;

use bytemuck::{Pod, Zeroable};
use eframe::egui_wgpu::wgpu;
use wgpu::util::DeviceExt;

use crate::mascot::model::scene::rig::{MeshKind, Part};
use crate::mascot::model::shapes::mesh::{self, MeshData, Vertex};
use crate::mascot::render::gpu::target::{COLOR, DEPTH, MSAA};

pub const MAX_PARTS: usize = 80;
pub const MAX_BLOBS: usize = 16;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub(in crate::mascot::render) struct Globals {
    pub(in crate::mascot::render) vp: [f32; 16],
    pub(in crate::mascot::render) cam: [f32; 4],
    pub(in crate::mascot::render) up: [f32; 4],
    pub(in crate::mascot::render) misc: [f32; 4],
    pub(in crate::mascot::render) lamp: [f32; 4],
    pub(in crate::mascot::render) tint: [f32; 4],
    pub(in crate::mascot::render) blobs: [[f32; 4]; MAX_BLOBS],
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub(in crate::mascot::render) struct DrawData {
    model: [f32; 16],
    n0: [f32; 4],
    n1: [f32; 4],
    n2: [f32; 4],
    col: [f32; 4],
    shade: [f32; 4],
    mat: [f32; 4],
    limb: [f32; 4],
    flags: [f32; 4],
    extra: [f32; 4],
}

impl DrawData {
    pub(in crate::mascot::render) fn new(p: &Part) -> Self {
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
                match p.mesh {
                    MeshKind::Capsule => 1.0,
                    MeshKind::Slab => 2.0,
                    _ => 0.0,
                },
                p.bend,
                p.mat.decal as u8 as f32,
                p.mat.spec2,
            ],
            extra: [p.mat.glow, p.phase, 0.0, 0.0],
        }
    }
}

pub(in crate::mascot::render) struct GpuMesh {
    vertices: wgpu::Buffer,
    indices: wgpu::Buffer,
    count: u32,
}

impl GpuMesh {
    pub(in crate::mascot::render) fn new(
        device: &wgpu::Device,
        name: &str,
        data: &MeshData,
    ) -> Self {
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

    pub(in crate::mascot::render) fn draw(&self, pass: &mut wgpu::RenderPass<'_>) {
        pass.set_vertex_buffer(0, self.vertices.slice(..));
        pass.set_index_buffer(self.indices.slice(..), wgpu::IndexFormat::Uint32);
        pass.draw_indexed(0..self.count, 0, 0..1);
    }
}

pub(in crate::mascot::render) struct Shared {
    pub(in crate::mascot::render) toon: wgpu::RenderPipeline,
    pub(in crate::mascot::render) ground: wgpu::RenderPipeline,
    pub(in crate::mascot::render) globals_layout: wgpu::BindGroupLayout,
    pub(in crate::mascot::render) draw_layout: wgpu::BindGroupLayout,
    shell: GpuMesh,
    sphere: GpuMesh,
    capsule: GpuMesh,
    slab: GpuMesh,
    drum: GpuMesh,
    arch: GpuMesh,
    pub(in crate::mascot::render) ground_mesh: GpuMesh,
    pub(in crate::mascot::render) stride: u64,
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
    pub(in crate::mascot::render) fn new(device: &wgpu::Device) -> Self {
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("ferris-code mascot"),
            source: wgpu::ShaderSource::Wgsl(include_str!("../shader.wgsl").into()),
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
            slab: GpuMesh::new(device, "mascot slab", &mesh::slab(4)),
            drum: GpuMesh::new(device, "mascot drum", &mesh::drum(36)),
            arch: GpuMesh::new(device, "mascot arch", &mesh::arch(28, 12)),
            ground_mesh: GpuMesh::new(device, "mascot ground", &mesh::ground()),
            stride,
        }
    }

    pub(in crate::mascot::render) fn mesh(&self, kind: MeshKind) -> &GpuMesh {
        match kind {
            MeshKind::Shell => &self.shell,
            MeshKind::Sphere => &self.sphere,
            MeshKind::Capsule => &self.capsule,
            MeshKind::Slab => &self.slab,
            MeshKind::Drum => &self.drum,
            MeshKind::Arch => &self.arch,
        }
    }
}
