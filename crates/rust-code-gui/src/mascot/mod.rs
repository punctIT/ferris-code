mod fx;
mod gpu;
mod math;
mod mesh;
mod rig;

use eframe::egui::{
    Color32, Context, Id, Painter, Pos2, Rect, Response, Sense, Ui, Vec2, Widget, pos2, vec2,
};
use glam::{Mat4, Vec3};

use common::Activity;

pub use gpu::install;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MascotState {
    Idle,
    Thinking,
    Working,
    Waiting,
    Done,
    Sleeping,
    Walking { right: bool },
    Held,
}

impl MascotState {
    #[cfg(test)]
    pub const ALL: [Self; 9] = [
        Self::Idle,
        Self::Thinking,
        Self::Working,
        Self::Waiting,
        Self::Done,
        Self::Sleeping,
        Self::Walking { right: true },
        Self::Walking { right: false },
        Self::Held,
    ];

    pub fn still_time(self) -> f32 {
        match self {
            Self::Idle => 1.2,
            Self::Thinking => 0.16,
            Self::Working => 0.32,
            Self::Waiting => 0.45,
            Self::Done => 1.45,
            Self::Sleeping => 1.0,
            Self::Walking { .. } => 0.3,
            Self::Held => 0.5,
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

pub fn set_reduce_motion(ctx: &Context, reduce: bool) {
    ctx.data_mut(|d| d.insert_temp(reduce_id(), reduce));
}

pub fn reduce_motion(ctx: &Context) -> bool {
    ctx.data(|d| d.get_temp::<bool>(reduce_id()))
        .unwrap_or(false)
}

fn reduce_id() -> Id {
    Id::unique("rust-code-mascot-reduce-motion")
}

pub struct Mascot {
    state: MascotState,
    size: f32,
}

impl Mascot {
    pub fn new(state: MascotState) -> Self {
        Self { state, size: 120.0 }
    }

    pub fn size(mut self, width: f32) -> Self {
        self.size = width;
        self
    }
}

impl Widget for Mascot {
    fn ui(self, ui: &mut Ui) -> Response {
        let (rect, resp) =
            ui.allocate_exact_size(Vec2::new(self.size, self.size / 2.0), Sense::hover());
        paint(ui.painter(), rect, self.state, resp.id);
        resp
    }
}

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

pub fn paint(painter: &Painter, box_rect: Rect, state: MascotState, id: Id) {
    let ctx = painter.ctx();
    let reduce = reduce_motion(ctx);
    let t = if reduce {
        state.still_time()
    } else {
        ctx.input(|i| i.time) as f32
    };
    draw(painter, box_rect, state, id, t);
    if !reduce {
        crate::pace::next_frame(ctx, crate::pace::LIVELY);
    }
}

pub fn draw(painter: &Painter, box_rect: Rect, state: MascotState, id: Id, t: f32) {
    let stage = stage_rect(box_rect);
    if !painter.clip_rect().intersects(stage) {
        return;
    }
    let pose = rig::pose(state, t);
    let scene = rig::scene(&pose);
    let vp = rig::view_proj();

    if !gpu::draw(painter, id, stage, &scene, pose.mouth, vp) {
        fallback(painter, box_rect);
    }
    fx::paint(
        painter,
        &pose,
        &scene.anchors,
        |p| project(vp, stage, p),
        box_rect.height(),
        t,
    );
}

fn fallback(p: &Painter, b: Rect) {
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
