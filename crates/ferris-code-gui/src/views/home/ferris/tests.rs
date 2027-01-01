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
