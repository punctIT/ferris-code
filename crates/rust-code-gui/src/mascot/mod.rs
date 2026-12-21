//! Mascota: Ferris 3D, cartoon, desenat în timp real (port din `assets/mascot/ferris3d.js`).
//!
//! ```ignore
//! ui.add(Mascot::new(MascotState::Working).size(60.0));
//! ```
//! Widget-ul ocupă o cutie 2:1 (`size` × `size/2`); Ferris și efectele (balonul de gândire,
//! "!", zzz) ies puțin din ea, mai ales în sus, fără să mute restul layout-ului.

mod fx;
mod gpu;
mod math;
mod mesh;
mod rig;

use eframe::egui::{
    Color32, Context, Id, Pos2, Rect, Response, Sense, Ui, Vec2, Widget, pos2, vec2,
};
use glam::{Mat4, Vec3};

use common::Activity;

pub use gpu::install;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MascotState {
    Idle,
    Thinking,
    Working,
    /// Are nevoie de utilizator.
    Waiting,
    Done,
    Sleeping,
}

impl MascotState {
    #[cfg(test)]
    pub const ALL: [Self; 6] = [
        Self::Idle,
        Self::Thinking,
        Self::Working,
        Self::Waiting,
        Self::Done,
        Self::Sleeping,
    ];

    /// Un moment reprezentativ, pentru când animațiile sunt oprite.
    fn still_time(self) -> f32 {
        match self {
            Self::Idle => 1.2,
            Self::Thinking => 0.16,
            Self::Working => 0.32,
            Self::Waiting => 0.45,
            Self::Done => 1.45,
            Self::Sleeping => 1.0,
        }
    }
}

impl From<Activity> for MascotState {
    fn from(a: Activity) -> Self {
        match a {
            Activity::Idle => Self::Idle,
            Activity::Thinking => Self::Thinking,
            Activity::Working => Self::Working,
            Activity::NeedsInput => Self::Waiting,
            Activity::Done => Self::Done,
        }
    }
}

/// Oprește sau pornește animațiile tuturor mascotelor.
pub fn set_reduce_motion(ctx: &Context, reduce: bool) {
    ctx.data_mut(|d| d.insert_temp(reduce_id(), reduce));
}

fn reduce_id() -> Id {
    Id::unique("rust-code-mascot-reduce-motion")
}

/// Widget-ul.
pub struct Mascot {
    state: MascotState,
    size: f32,
}

impl Mascot {
    pub fn new(state: MascotState) -> Self {
        Self { state, size: 120.0 }
    }

    /// Lățimea cutiei (înălțimea e jumătate).
    pub fn size(mut self, width: f32) -> Self {
        self.size = width;
        self
    }
}

impl Widget for Mascot {
    fn ui(self, ui: &mut Ui) -> Response {
        let (rect, resp) =
            ui.allocate_exact_size(Vec2::new(self.size, self.size / 2.0), Sense::hover());
        paint(ui, rect, self.state, resp.id);
        resp
    }
}

/// Zona în care desenăm: cutia plus marginile pentru efecte.
pub fn stage_rect(box_rect: Rect) -> Rect {
    let (w, h) = (box_rect.width(), box_rect.height());
    Rect::from_min_max(
        pos2(
            box_rect.left() - rig::MARGIN_X * w,
            box_rect.top() - rig::MARGIN_TOP * h,
        ),
        pos2(
            box_rect.right() + rig::MARGIN_X * w,
            box_rect.bottom() + rig::MARGIN_BOTTOM * h,
        ),
    )
}

fn project(vp: Mat4, stage: Rect, p: Vec3) -> Pos2 {
    let c = vp * p.extend(1.0);
    let (x, y) = (c.x / c.w, c.y / c.w);
    pos2(
        stage.left() + (x * 0.5 + 0.5) * stage.width(),
        stage.top() + (0.5 - y * 0.5) * stage.height(),
    )
}

/// Desenează mascota în `box_rect` (2:1). `id` trebuie să fie stabil de la un frame la altul.
pub fn paint(ui: &Ui, box_rect: Rect, state: MascotState, id: Id) {
    let stage = stage_rect(box_rect);
    if !ui.is_rect_visible(stage) {
        return;
    }
    let ctx = ui.ctx();
    let reduce = ctx
        .data(|d| d.get_temp::<bool>(reduce_id()))
        .unwrap_or(false);
    let t = if reduce {
        state.still_time()
    } else {
        ctx.input(|i| i.time) as f32
    };
    let pose = rig::pose(state, t);
    let scene = rig::scene(&pose);
    let vp = rig::view_proj();

    if !gpu::draw(ui, id, stage, &scene, pose.mouth, vp) {
        fallback(ui, box_rect);
    }
    fx::paint(
        ui.painter(),
        &pose,
        &scene.anchors,
        |p| project(vp, stage, p),
        box_rect.height(),
        t,
    );
    if !reduce {
        ctx.request_repaint();
    }
}

/// Fără wgpu: un Ferris plat, ca să nu rămână gol.
fn fallback(ui: &Ui, b: Rect) {
    let p = ui.painter();
    let c = pos2(b.center().x, b.top() + b.height() * 0.55);
    p.add(eframe::egui::Shape::ellipse_filled(
        c,
        vec2(b.width() * 0.36, b.height() * 0.32),
        crate::theme::color::FERRIS,
    ));
    for s in [-1.0, 1.0] {
        p.circle_filled(
            c + vec2(s * b.width() * 0.08, -b.height() * 0.06),
            b.height() * 0.07,
            Color32::from_rgb(0x16, 0x11, 0x11),
        );
    }
}
