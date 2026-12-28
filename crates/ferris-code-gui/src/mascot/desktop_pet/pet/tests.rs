use common::SessionId;

use super::*;
use crate::state::popups::notices::{News, Place};

fn resting_pet() -> Pet {
    let mut pet = Pet::new(SharedNotices::default());
    pet.pos = pos2(500.0, 900.0);
    pet.mode = Mode::Rest;
    pet.until = 1e9;
    pet
}

fn at(pet: &mut Pet, cursor: Pos2, down: bool, now: f64) -> bool {
    pet.feel(Some(cursor), 1.0);
    let pressed = down && !pet.was_down;
    pet.was_down = down;
    pet.input(Some(cursor), pressed, down, 1.0 / 60.0, 1.0, now)
}

fn land(pet: &mut Pet, now: &mut f64, ground: f32) {
    for _ in 0..600 {
        *now += 1.0 / 60.0;
        pet.step(1.0 / 60.0, *now, 1.0, ground, 0.0, 1800.0);
        if pet.mode != Mode::Fall {
            break;
        }
    }
}

#[test]
fn he_can_be_carried_again_and_again() {
    let mut pet = resting_pet();
    let ground = pet.pos.y;
    let mut now = 0.0;
    for round in 0..3 {
        let c = pet.body(1.0).center();
        at(&mut pet, c, true, now);
        for i in 1..=6 {
            now += 1.0 / 60.0;
            at(&mut pet, c + vec2(40.0, -25.0) * i as f32, true, now);
        }
        assert_eq!(pet.mode, Mode::Held, "round {round}");
        at(&mut pet, c + vec2(240.0, -150.0), false, now);
        assert_eq!(pet.mode, Mode::Fall, "round {round}");
        land(&mut pet, &mut now, ground);
        assert_eq!(pet.pos.y, ground, "round {round}");
    }
}

#[test]
fn only_a_double_click_opens_the_app() {
    let mut pet = resting_pet();
    let c = pet.body(1.0).center();
    let click = |pet: &mut Pet, now: f64| {
        assert!(!at(pet, c, true, now));
        assert!(at(pet, c, false, now + 0.05));
        pet.clicked(None, false, now + 0.05);
        std::mem::take(&mut pet.open)
    };
    assert!(!click(&mut pet, 0.0));
    assert_eq!(pet.mode, Mode::Party);
    assert!(!click(&mut pet, 1.0));
    assert!(click(&mut pet, 1.3));
    assert!(!click(&mut pet, 1.5));
}

#[test]
fn walking_under_a_still_cursor_catches_nothing() {
    let mut pet = resting_pet();
    let c = pet.body(1.0).center();
    let away = vec2(400.0, 0.0);
    pet.pos += away;
    at(&mut pet, c, false, 0.0);
    pet.pos -= away;
    assert!(!at(&mut pet, c, true, 0.1));
    assert!(!at(&mut pet, c, false, 0.2));
    assert!(!at(&mut pet, c + vec2(1.0, 0.0), false, 0.3));
    assert!(!at(&mut pet, c + vec2(1.0, 0.0), true, 0.4));
    assert!(at(&mut pet, c + vec2(1.0, 0.0), false, 0.5));
}

#[test]
fn a_click_that_goes_to_another_window_is_not_his() {
    let mut pet = resting_pet();
    let c = Some(pet.body(1.0).center());
    assert!(!pet.catches(c));
    pet.passthrough = Some(true);
    assert!(!pet.catches(c));
    pet.passthrough = Some(false);
    assert!(!pet.catches(c));
}

#[test]
fn a_press_beside_him_does_nothing() {
    let mut pet = resting_pet();
    let c = pet.body(1.0).right_top() + vec2(30.0, -30.0);
    assert!(!at(&mut pet, c, true, 0.0));
    assert!(pet.press.is_none());
    assert!(!at(&mut pet, c, false, 0.1));
}

#[test]
fn he_can_be_carried_and_falls_back_down() {
    let mut pet = resting_pet();
    let start = pet.pos;
    let c = pet.body(1.0).center();
    at(&mut pet, c, true, 0.0);
    for i in 1..=10 {
        at(
            &mut pet,
            c + vec2(-10.0, -30.0) * i as f32,
            true,
            f64::from(i) / 60.0,
        );
    }
    assert_eq!(pet.mode, Mode::Held);
    assert_eq!(pet.pos, start + vec2(-100.0, -300.0));
    assert!(!at(&mut pet, c + vec2(-100.0, -300.0), false, 0.2));
    assert_eq!(pet.mode, Mode::Fall);
    let mut now = 0.2;
    for _ in 0..600 {
        now += 1.0 / 60.0;
        pet.step(1.0 / 60.0, now, 1.0, start.y, 0.0, 1800.0);
        if pet.mode != Mode::Fall {
            break;
        }
    }
    assert_eq!(pet.mode, Mode::Party);
    assert_eq!(pet.pos.y, start.y);
    assert!(pet.pos.x < start.x);
}

#[test]
fn ferris_fits_his_window() {
    let window = Rect::from_min_size(Pos2::ZERO, window_size());
    let stage = stage_in_window();
    assert!(window.contains_rect(box_on_stage().translate(stage)));
    assert!(
        window.contains_rect(mascot::body(&Context::default(), box_on_stage()).translate(stage))
    );
    let widest_shift = bubble::WIDTH / 2.0 + SCREEN_GAP - stage_size().x / 2.0;
    assert!(window.width() / 2.0 >= widest_shift + bubble::WIDTH / 2.0);
}

#[test]
fn he_tells_the_news_and_a_click_opens_that_session() {
    let mut pet = resting_pet();
    pet.notices.lock().go(Place::Pet);
    assert!(pet.listen(0.0).is_none());
    for id in 1..=2 {
        pet.notices
            .lock()
            .raise(SessionId(id), News::AnswerReady, "Session");
    }
    let mut now = 0.0;
    let mut hear = |pet: &mut Pet, secs: f64| {
        let mut told = None;
        for _ in 0..(secs * 60.0) as usize {
            now += 1.0 / 60.0;
            let news = pet.listen(now);
            pet.react(news.as_ref().map(|(n, _)| n.number), now, 0.0, 1800.0);
            told = news.map(|(notice, waiting)| (notice.session.0, waiting));
        }
        told
    };
    assert_eq!(hear(&mut pet, 1.0), Some((1, 1)));
    assert_eq!(pet.mode, Mode::Tell);
    assert_eq!(pet.cue().state, MascotState::Announcing);
    let first = pet.cue();
    assert_eq!(hear(&mut pet, 6.5), Some((2, 0)));
    assert_ne!(pet.cue(), first);

    let c = pet.body(1.0).center();
    assert!(!at(&mut pet, c, true, 8.0));
    assert!(at(&mut pet, c, false, 8.1));
    let (notice, _) = pet.listen(8.1).unwrap();
    pet.clicked(Some(&notice), false, 8.1);
    assert_eq!(pet.notices.lock().take_opened(), None);
    assert_eq!(pet.mode, Mode::Tell);
    pet.clicked(Some(&notice), true, 9.0);
    assert_eq!(pet.notices.lock().take_opened(), Some(SessionId(2)));
    assert!(!pet.open);
    assert_eq!(hear(&mut pet, 1.0), None);
    assert_ne!(pet.mode, Mode::Tell);
}

#[test]
fn the_bubble_is_part_of_him() {
    let mut pet = resting_pet();
    let above = pet.pos + vec2(stage_size().x / 2.0, -30.0);
    assert!(!pet.touches(above, 1.0) && !pet.on_bubble(above, 1.0));
    let middle = window_size().x / 2.0;
    pet.bubble = Some(Rect::from_center_size(
        pos2(middle, ABOVE - 30.0),
        vec2(100.0, 40.0),
    ));
    assert!(pet.touches(above, 1.0) && pet.on_bubble(above, 1.0));
    assert!(!pet.on_bubble(pet.body(1.0).center(), 1.0));
    assert!(!pet.touches(above - vec2(60.0, 0.0), 1.0));
}

#[test]
fn he_gets_around_to_everything() {
    let mut pet = Pet::new(SharedNotices::default());
    let mut seen = Vec::new();
    for i in 0..500 {
        pet.next(f64::from(i), 0.0, 1000.0);
        if !seen.contains(&pet.mode) {
            seen.push(pet.mode);
        }
    }
    for mode in [Mode::Walk, Mode::Rest, Mode::Tinker, Mode::Party, Mode::Nap] {
        assert!(seen.contains(&mode), "{mode:?}");
    }
    pet.naps = false;
    for i in 0..500 {
        pet.next(f64::from(i), 0.0, 1000.0);
        assert_ne!(pet.mode, Mode::Nap);
    }
}

#[test]
fn every_mode_plays_its_own_state() {
    let mut pet = resting_pet();
    let mut state = |mode, hover| {
        pet.mode = mode;
        pet.hover = hover;
        pet.cue().state
    };
    assert_eq!(state(Mode::Rest, false), MascotState::Idle);
    assert_eq!(state(Mode::Tinker, false), MascotState::Working);
    assert_eq!(state(Mode::Tinker, true), MascotState::Waiting);
    assert_eq!(state(Mode::Fall, true), MascotState::Held);
    assert_eq!(
        state(Mode::Walk, false),
        MascotState::Walking { right: false }
    );
}

#[test]
fn choices_stay_in_range() {
    let mut pet = Pet::new(SharedNotices::default());
    for i in 0..500 {
        let r = pet.rand();
        assert!((0.0..1.0).contains(&r));
        pet.next(f64::from(i), 0.0, 1000.0);
        assert!(pet.until > pet.since);
        assert_ne!(pet.mode, Mode::Held);
    }
}
