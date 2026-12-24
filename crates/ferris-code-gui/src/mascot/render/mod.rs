pub mod effects;
pub mod gpu;

use std::collections::HashMap;
use std::mem::size_of;
use std::sync::{Arc, Mutex};

use eframe::egui::{self, Color32, Id, Rect, TextureId, pos2};
use eframe::egui_wgpu::{self, CallbackTrait, RenderState, wgpu};
use glam::Mat4;

use crate::mascot::animation::pose::Pose;
use crate::mascot::model::scene::camera::CAM_EYE;
use crate::mascot::model::scene::rig::{MeshKind, Scene};
use crate::mascot::render::gpu::pipeline::{DrawData, Globals, MAX_BLOBS, MAX_PARTS, Shared};
use crate::mascot::render::gpu::target::Target;

const MAX_SIDE: f32 = 1400.0;
const STALE_SECS: f64 = 4.0;

struct Instance {
    target: Arc<Target>,
    texture: TextureId,
    drawn_at: f64,
}

struct Runtime {
    render_state: RenderState,
    shared: Arc<Shared>,
    instances: Mutex<HashMap<Id, Instance>>,
}

fn runtime_id() -> Id {
    Id::unique("ferris-code-mascot-gpu")
}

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
    fn target(&self, id: Id, size: [u32; 2], now: f64) -> (Arc<Target>, TextureId) {
        let device = &self.render_state.device;
        let mut map = self
            .instances
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);

        let stale: Vec<Id> = map
            .iter()
            .filter(|(_, i)| i.drawn_at + STALE_SECS < now)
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
            inst.drawn_at = now;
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
                drawn_at: now,
            },
        );
        (target, texture)
    }
}

pub fn draw(
    painter: &egui::Painter,
    id: Id,
    stage: Rect,
    scene: &Scene,
    pose: &Pose,
    vp: Mat4,
) -> bool {
    let ctx = painter.ctx();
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
    let now = ctx.input(|i| i.time);
    let (target, texture) = runtime.target(id, size, now);

    let mut blobs = [[0.0; 4]; MAX_BLOBS];
    for (slot, b) in blobs.iter_mut().zip(&scene.blobs) {
        *slot = *b;
    }
    let globals = Globals {
        vp: vp.to_cols_array(),
        cam: CAM_EYE.extend(1.0).to_array(),
        up: scene.up.extend(0.0).to_array(),
        misc: [
            pose.mouth,
            scene.blobs.len().min(MAX_BLOBS) as f32,
            0.0,
            0.0,
        ],
        lamp: pose
            .body
            .frame()
            .transform_point3(pose.lamp.at)
            .extend(pose.lamp.power)
            .to_array(),
        tint: pose.lamp.color.extend(0.0).to_array(),
        blobs,
    };
    let parts = scene
        .parts
        .iter()
        .take(MAX_PARTS)
        .map(|p| (p.mesh, DrawData::new(p)))
        .collect();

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
            label: Some("ferris-code mascot"),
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
    }
}
