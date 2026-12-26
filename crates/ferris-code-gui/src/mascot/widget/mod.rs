pub(super) mod state;

use eframe::egui::{
    Color32, Context, Id, Painter, Pos2, Rect, Response, Sense, Ui, Vec2, Widget, pos2, vec2,
};
use glam::{Mat4, Vec3};

use crate::mascot::animation::performance::actor::{Actor, Cue};
use crate::mascot::animation::{Playbill, acts, pose};
use crate::mascot::model::scene::{camera, rig};
use crate::mascot::own;
use crate::mascot::render::{self, effects};
use crate::mascot::widget::state::MascotState;
use crate::ui::motion::frame_pacing;

pub fn set_reduce_motion(ctx: &Context, reduce: bool) {
    ctx.data_mut(|d| d.insert_temp(reduce_id(), reduce));
}

pub fn reduce_motion(ctx: &Context) -> bool {
    ctx.data(|d| d.get_temp::<bool>(reduce_id()))
        .unwrap_or(false)
}

fn reduce_id() -> Id {
    Id::unique("ferris-code-mascot-reduce-motion")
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
        let room = ui
            .clip_rect()
            .expand2(vec2(camera::MARGIN_X * rect.width(), 0.0));
        let painter = ui.painter().with_clip_rect(room);
        paint(&painter, rect, self.state, resp.id);
        resp
    }
}

pub fn stage_rect(box_rect: Rect) -> Rect {
    let (w, h) = (box_rect.width(), box_rect.height());
    Rect::from_min_max(
        pos2(
            box_rect.left() - camera::MARGIN_X * w,
            box_rect.top() - camera::MARGIN_TOP * h,
        ),
        pos2(
            box_rect.right() + camera::MARGIN_X * w,
            box_rect.bottom() + camera::MARGIN_BOTTOM * h,
        ),
    )
}

pub fn body(ctx: &Context, box_rect: Rect) -> Rect {
    if own::worn(ctx).is_some() {
        return own::stage::body(box_rect);
    }
    let size = box_rect.size();
    Rect::from_min_max(
        box_rect.min + vec2(0.06 * size.x, -0.12 * size.y),
        box_rect.max + vec2(-0.06 * size.x, 0.05 * size.y),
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

fn playbill_id() -> Id {
    Id::unique("ferris-code-mascot-playbill")
}

fn perform(ctx: &Context, id: Id, cue: Cue) -> pose::Pose {
    let now = ctx.input(|i| i.time);
    let actor_id = id.with("actor");
    ctx.data_mut(|d| {
        let mut bill: Playbill = d.get_temp(playbill_id()).unwrap_or_default();
        let pose = d
            .get_temp_mut_or_default::<Actor>(actor_id)
            .perform(&mut bill, cue, now);
        d.insert_temp(playbill_id(), bill);
        pose
    })
}

fn still(state: MascotState) -> pose::Pose {
    acts::for_state(state)[0].at(state.still_time(), state.direction())
}

pub fn paint(painter: &Painter, box_rect: Rect, state: MascotState, id: Id) {
    let ctx = painter.ctx();
    let reduce = reduce_motion(ctx);
    draw(painter, box_rect, state, id, reduce);
    if !reduce {
        frame_pacing::next_frame(ctx, frame_pacing::CALM);
    }
}

pub fn draw(painter: &Painter, box_rect: Rect, cue: impl Into<Cue>, id: Id, frozen: bool) {
    let stage = stage_rect(box_rect);
    if !painter.clip_rect().intersects(stage) {
        return;
    }
    let cue = cue.into();
    if let Some(mascot) = own::worn(painter.ctx()) {
        own::stage::draw(painter, box_rect, &mascot, cue, id, frozen);
        return;
    }
    let pose = if frozen {
        still(cue.state)
    } else {
        perform(painter.ctx(), id, cue)
    };
    show(painter, box_rect, &pose, id);
}

fn show(painter: &Painter, box_rect: Rect, pose: &pose::Pose, id: Id) {
    let stage = stage_rect(box_rect);
    let scene = rig::scene(pose);
    let vp = camera::view_proj();
    if !render::draw(painter, id, stage, &scene, pose, vp) {
        fallback(painter, box_rect);
    }
    effects::paint(
        painter,
        pose,
        &scene.anchors,
        |p| project(vp, stage, p),
        box_rect.height(),
    );
}

fn fallback(p: &Painter, b: Rect) {
    let c = pos2(b.center().x, b.top() + b.height() * 0.55);
    p.add(eframe::egui::Shape::ellipse_filled(
        c,
        vec2(b.width() * 0.36, b.height() * 0.32),
        crate::ui::theme::color::ferris(),
    ));
    for s in [-1.0, 1.0] {
        p.circle_filled(
            c + vec2(s * b.width() * 0.08, -b.height() * 0.06),
            b.height() * 0.07,
            Color32::from_rgb(0x16, 0x11, 0x11),
        );
    }
}
