use eframe::egui::{CursorIcon, Id, LayerId, Order, Pos2, Rect, Sense, Ui, Vec2, vec2};

use crate::mascot::{self, Cue, MascotState};
use crate::ui::frame_pacing;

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
    let hit = Rect::from_min_max(
        rect.min + vec2(0.08 * rect.width(), -0.1 * rect.height()),
        rect.max - vec2(0.08 * rect.width(), 0.0),
    );
    let resp = ui.interact(hit, id.with("grab"), Sense::click_and_drag());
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
    if resp.dragged() {
        ctx.set_cursor_icon(CursorIcon::Grabbing);
    } else if resp.hovered() {
        ctx.set_cursor_icon(CursorIcon::Grab);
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
        ctx.request_repaint();
    } else if resting == MascotState::Sleeping && poke.is_none() && !reduce {
        frame_pacing::next_frame(&ctx, frame_pacing::CALM);
    } else if !reduce || poke.is_some() {
        frame_pacing::next_frame(&ctx, frame_pacing::LIVELY);
    }
    ctx.data_mut(|d| d.insert_temp(id, toy));
}

#[cfg(test)]
mod tests {
    use eframe::egui::{Context, Event, Modifiers, PointerButton, RawInput, pos2};

    use super::*;

    const DT: f64 = 1.0 / 60.0;
    const WINDOW: Rect = Rect::from_min_max(Pos2::ZERO, pos2(1200.0, 800.0));
    const COMPOSER: Rect = Rect::from_min_max(pos2(240.0, 295.0), pos2(960.0, 445.0));

    fn home() -> Rect {
        Rect::from_min_size(pos2(700.0, 200.0), vec2(150.0, 75.0))
    }

    struct Play {
        ctx: Context,
        time: f64,
    }

    impl Play {
        fn new() -> Self {
            Self {
                ctx: Context::default(),
                time: 0.0,
            }
        }

        fn frame(&mut self, events: Vec<Event>) -> Toy {
            self.time += DT;
            let id = Id::unique("toy-test");
            let input = RawInput {
                screen_rect: Some(WINDOW),
                time: Some(self.time),
                events,
                ..Default::default()
            };
            let mut out = self.ctx.run_ui(input, |ui| {
                toy(ui, home(), &[COMPOSER], MascotState::Idle, id);
            });
            out.textures_delta.clear();
            self.ctx.data(|d| d.get_temp(id)).unwrap_or_default()
        }

        fn button(&mut self, pos: Pos2, pressed: bool) -> Toy {
            self.frame(vec![Event::PointerButton {
                pos,
                button: PointerButton::Primary,
                pressed,
                modifiers: Modifiers::NONE,
            }])
        }

        fn drag_to(&mut self, to: Pos2) -> Toy {
            let from = home().center();
            self.frame(vec![Event::PointerMoved(from)]);
            self.button(from, true);
            for i in 1..=12 {
                self.frame(vec![Event::PointerMoved(from.lerp(to, i as f32 / 12.0))]);
            }
            for _ in 0..20 {
                self.frame(vec![]);
            }
            self.frame(vec![])
        }
    }

    #[test]
    fn he_walks_home_around_the_composer() {
        let mut play = Play::new();
        let dropped = pos2(600.0, 600.0);
        let held = play.drag_to(dropped);
        assert_eq!(held.trip, Trip::Held);
        assert!((home().center() + held.offset).distance(dropped) < 2.0);

        play.button(dropped, false);
        play.frame(vec![Event::PointerMoved(pos2(20.0, 20.0))]);
        let body = COMPOSER.expand2(ELBOW - Vec2::splat(4.0));
        let mut last = held.offset;
        let mut frames = 0;
        loop {
            let toy = play.frame(vec![]);
            frames += 1;
            if toy.trip == Trip::Home {
                break;
            }
            let step = (toy.offset - last).length();
            assert!(step <= WALK * DT as f32 + 0.1, "jumped {step}");
            let at = home().center() + toy.offset;
            assert!(!body.contains(at), "walked over the composer at {at:?}");
            last = toy.offset;
            assert!(frames < 60 * 15, "still at {at:?}");
        }
        let secs = f64::from(frames) * DT;
        assert!((4.0..9.0).contains(&secs), "took {secs}");
    }

    #[test]
    fn dropped_on_the_composer_he_steps_off_and_goes_home() {
        let mut play = Play::new();
        let dropped = pos2(500.0, 380.0);
        play.drag_to(dropped);
        play.button(dropped, false);
        play.frame(vec![Event::PointerMoved(pos2(20.0, 20.0))]);
        let frames = (0..60 * 10).find(|_| play.frame(vec![]).trip == Trip::Home);
        assert!(frames.is_some());
    }

    #[test]
    fn a_thrown_crab_slides_a_little_and_stays_in_the_window() {
        let mut toy = Toy {
            trip: Trip::Landing,
            offset: vec2(300.0, 0.0),
            vel: vec2(MAX_FLING, 0.0),
            ..Default::default()
        };
        let bounds = WINDOW.shrink(EDGE);
        while toy.trip == Trip::Landing {
            toy.slide(home().center(), bounds, 0.0, DT as f32);
        }
        let at = home().center() + toy.offset;
        assert!(bounds.contains(at), "{at:?}");
        assert!(toy.offset.x > 340.0);
        assert!(!toy.right);
    }

    #[test]
    fn a_click_makes_him_celebrate() {
        let mut play = Play::new();
        let at = home().center();
        play.frame(vec![Event::PointerMoved(at)]);
        play.button(at, true);
        let toy = play.button(at, false);
        assert_eq!(toy.poked, Some(play.time));
        assert_eq!(toy.offset, Vec2::ZERO);
    }

    #[test]
    fn a_click_on_the_way_makes_him_stop() {
        let mut play = Play::new();
        let dropped = pos2(1050.0, 600.0);
        play.drag_to(dropped);
        play.button(dropped, false);
        for _ in 0..60 {
            play.frame(vec![]);
        }
        let at = home().center() + play.frame(vec![]).offset;
        play.frame(vec![Event::PointerMoved(at)]);
        play.button(at, true);
        play.button(at, false);
        for _ in 0..60 {
            play.frame(vec![]);
        }
        let stopped = play.frame(vec![]).offset;
        for _ in 0..30 {
            play.frame(vec![]);
        }
        assert_eq!(play.frame(vec![]).offset, stopped);
        let home = (0..60 * 15).find(|_| play.frame(vec![]).trip == Trip::Home);
        assert!(home.is_some());
    }
}
