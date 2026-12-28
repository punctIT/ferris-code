#[cfg(test)]
mod tests;

use eframe::egui::{CursorIcon, Id, LayerId, Order, Pos2, Rect, Sense, Ui, Vec2, vec2};

use crate::mascot::{self, Cue, MascotState};
use crate::ui::motion::frame_pacing;

#[derive(Debug, Clone, Copy, Default, PartialEq)]
enum Trip {
    #[default]
    Home,
    Held,
    Landing,
    Walking,
}

#[derive(Clone, Copy, Default)]
struct Toy {
    trip: Trip,
    since: f64,
    offset: Vec2,
    vel: Vec2,
    right: bool,
    poked: Option<f64>,
    last: Option<f64>,
}

const POKE: f64 = mascot::CELEBRATION as f64;
const FLING: f32 = 0.35;
const MAX_FLING: f32 = 700.0;
const GRIP: f32 = 6.0;
const LANDED: f32 = 40.0;
const WALK: f32 = 140.0;
const PUSH: f32 = 420.0;
const BRAKE: f32 = 200.0;
const ELBOW: Vec2 = vec2(72.0, 44.0);
const EDGE: f32 = 40.0;
const AWAY: f64 = 1.0;

impl Toy {
    fn go(&mut self, trip: Trip, now: f64) {
        self.trip = trip;
        self.since = now;
    }

    fn arrive(&mut self) {
        self.trip = Trip::Home;
        self.offset = Vec2::ZERO;
        self.vel = Vec2::ZERO;
    }

    fn slide(&mut self, home: Pos2, bounds: Rect, now: f64, dt: f32) {
        self.vel *= (-GRIP * dt).exp();
        let at = home + self.offset + self.vel * dt;
        for axis in 0..2 {
            let leaving = (at[axis] < bounds.min[axis] && self.vel[axis] < 0.0)
                || (at[axis] > bounds.max[axis] && self.vel[axis] > 0.0);
            if leaving {
                self.vel[axis] = 0.0;
            }
        }
        self.offset += self.vel * dt;
        if self.vel.length() < LANDED {
            self.right = self.offset.x < 0.0;
            self.go(Trip::Walking, now);
        }
    }

    fn walk(&mut self, home: Pos2, walls: &[Rect], bounds: Rect, pause: bool, dt: f32) {
        let at = home + self.offset;
        let leg = mascot::route(at, home, walls, bounds);
        if leg.left < 1.0 {
            self.arrive();
            return;
        }
        let heading = (leg.toward - at).normalized();
        let speed = if pause {
            0.0
        } else {
            (2.0 * BRAKE * leg.left).sqrt().min(WALK)
        };
        let change = heading * speed - self.vel;
        self.vel += change.normalized() * change.length().min(PUSH * dt);
        self.offset += self.vel * dt;
        if heading.x.abs() > 0.3 {
            self.right = heading.x > 0.0;
        }
    }

    fn strolls(&self) -> bool {
        self.trip == Trip::Walking && (self.offset.length() > 30.0 || self.vel.length() > 70.0)
    }
}

pub(super) fn toy(ui: &mut Ui, home: Rect, obstacles: &[Rect], resting: MascotState, id: Id) {
    let ctx = ui.ctx().clone();
    let now = ctx.input(|i| i.time);
    let reduce = mascot::reduce_motion(&ctx);
    let mut toy: Toy = ctx.data(|d| d.get_temp(id)).unwrap_or_default();
    let gone = toy.last.map_or(0.0, |last| now - last);
    if gone > AWAY {
        toy.arrive();
    }
    let dt = (gone as f32).clamp(0.0, 0.05);
    toy.last = Some(now);

    let rect = home.translate(toy.offset);
    let body = mascot::body(&ctx, rect);
    let resp = ui.interact(body, id.with("grab"), Sense::click_and_drag());
    if resp.clicked() {
        toy.poked = Some(now);
    }
    let poke = toy.poked.filter(|at| now - at < POKE);
    let bounds = ctx.content_rect().shrink(EDGE);
    if resp.dragged() {
        toy.trip = Trip::Held;
        toy.poked = None;
        toy.offset += resp.drag_delta();
        let fling = ctx.input(|i| i.pointer.velocity()) * FLING;
        toy.vel = fling.normalized() * fling.length().min(MAX_FLING);
    } else {
        match toy.trip {
            Trip::Home => {}
            _ if reduce => toy.arrive(),
            Trip::Held => toy.go(Trip::Landing, now),
            Trip::Landing => toy.slide(home.center(), bounds, now, dt),
            Trip::Walking => {
                let walls: Vec<Rect> = obstacles.iter().map(|r| r.expand2(ELBOW)).collect();
                toy.walk(home.center(), &walls, bounds, poke.is_some(), dt);
            }
        }
    }
    if resp.dragged() || resp.hovered() {
        ctx.set_cursor_icon(CursorIcon::Move);
    }

    let cue: Cue = match poke {
        _ if matches!(toy.trip, Trip::Held | Trip::Landing) => MascotState::Held.into(),
        Some(at) => Cue::again(MascotState::Done, at),
        None if toy.strolls() => Cue::one_act(MascotState::Walking { right: toy.right }, toy.since),
        None if resp.hovered() && resting == MascotState::Idle => MascotState::Waiting.into(),
        None => resting.into(),
    };
    let rect = home.translate(toy.offset);
    if toy.trip == Trip::Home {
        mascot::draw(ui.painter(), rect, cue, id, reduce);
    } else {
        let painter = ctx.layer_painter(LayerId::new(Order::Foreground, id.with("lifted")));
        mascot::draw(&painter, rect, cue, id, reduce);
    }
    if toy.trip != Trip::Home {
        frame_pacing::next_frame(&ctx, frame_pacing::LIVELY);
    } else if resting == MascotState::Sleeping && poke.is_none() && !reduce {
        frame_pacing::next_frame(&ctx, frame_pacing::QUIET);
    } else if !reduce || poke.is_some() {
        frame_pacing::next_frame(&ctx, frame_pacing::CALM);
    }
    ctx.data_mut(|d| d.insert_temp(id, toy));
}
