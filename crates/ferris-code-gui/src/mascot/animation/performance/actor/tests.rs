use std::collections::HashSet;

use super::*;
use crate::mascot::animation::acts::{self, PER_STATE};

const FRAME: f64 = 1.0 / 60.0;

fn act_of(actor: &Actor) -> Act {
    actor.now_playing.as_ref().unwrap().act
}

#[test]
fn every_act_of_a_state_gets_its_turn_without_repeats() {
    let mut bill = Playbill::default();
    for state in MascotState::ALL {
        let mut last = None;
        let mut seen = HashSet::new();
        for i in 0..PER_STATE * 2 {
            let act = bill.pick(state, i as f64 * 3.1);
            assert_ne!(Some(act), last, "{state:?}");
            assert!(acts::for_state(state).contains(&act));
            seen.insert(act);
            last = Some(act);
        }
        assert_eq!(seen.len(), PER_STATE, "{state:?}");
    }
}

#[test]
fn acts_alternate_while_the_state_stays() {
    let mut bill = Playbill::default();
    let mut actor = Actor::default();
    let mut order = Vec::new();
    for i in 0..60 * 60 {
        actor.perform(&mut bill, MascotState::Idle.into(), f64::from(i) * FRAME);
        let act = act_of(&actor);
        if order.last() != Some(&act) {
            order.push(act);
        }
    }
    assert!(order.len() >= 5, "{order:?}");
    assert_eq!(order.iter().collect::<HashSet<_>>().len(), PER_STATE);
}

#[test]
fn changes_never_jump() {
    let mut bill = Playbill::default();
    let mut actor = Actor::default();
    let mut last: Option<Pose> = None;
    for i in 0..60 * 90 {
        let state = MascotState::ALL[(i / 170) % MascotState::ALL.len()];
        let p = actor.perform(&mut bill, state.into(), i as f64 * FRAME);
        if let Some(q) = last {
            let step = (p.body.y - q.body.y).abs().max((p.body.x - q.body.x).abs());
            assert!(step < 0.09, "{:?} moved {step}", act_of(&actor));
            for c in 0..2 {
                let step = p.claw[c].w.distance(q.claw[c].w);
                assert!(step < 0.3, "{:?} claw moved {step}", act_of(&actor));
            }
        }
        last = Some(p);
    }
}

#[test]
fn turning_around_keeps_the_act() {
    let mut bill = Playbill::default();
    let mut actor = Actor::default();
    let walk = |right| MascotState::Walking { right };
    actor.perform(&mut bill, walk(true).into(), 0.0);
    let act = act_of(&actor);
    actor.perform(&mut bill, walk(false).into(), 0.1);
    assert_eq!(act_of(&actor), act);
}

#[test]
fn one_act_lasts_until_the_next_take() {
    let mut bill = Playbill::default();
    let mut actor = Actor::default();
    let mut acts = Vec::new();
    for i in 0..60 * 40 {
        let since = if i < 60 * 20 { 0.0 } else { 20.0 };
        let cue = Cue::one_act(MascotState::Idle, since);
        actor.perform(&mut bill, cue, f64::from(i) * FRAME);
        if acts.last() != Some(&act_of(&actor)) {
            acts.push(act_of(&actor));
        }
    }
    assert_eq!(acts.len(), 2, "{acts:?}");
}

#[test]
fn acts_can_run_past_their_length() {
    let mut jumps = Vec::new();
    let repeating = MascotState::ALL
        .into_iter()
        .filter(|state| *state != MascotState::Done);
    for state in repeating {
        for act in acts::for_state(state) {
            let mut last = act.pose(0.0, state.direction());
            let mut check = |what: &str, step: f32, limit: f32, secs: f32| {
                if step >= limit {
                    jumps.push(format!("{act:?} {what} moved {step:.2} at {secs:.2}"));
                }
            };
            for i in 1..60 * 30 {
                let secs = i as f32 * FRAME as f32;
                let p = act.pose(secs, state.direction());
                let body = (p.body.y - last.body.y)
                    .abs()
                    .max((p.body.x - last.body.x).abs());
                check("body", body, 0.09, secs);
                for c in 0..2 {
                    let claw = p.claw[c].w.distance(last.claw[c].w);
                    check("claw", claw, 0.3, secs);
                }
                let mouth = (p.mouth - last.mouth).abs();
                check("mouth", mouth, 0.3, secs);
                let size = |p: &Pose| p.props.iter().map(|x| x.size).sum::<f32>();
                let props = (size(&p) - size(&last)).abs();
                check("props", props, 0.45, secs);
                last = p;
            }
        }
    }
    assert!(jumps.is_empty(), "{jumps:#?}");
}

#[test]
fn a_new_take_starts_a_new_act() {
    let mut bill = Playbill::default();
    let mut actor = Actor::default();
    actor.perform(&mut bill, Cue::again(MascotState::Done, 1.0), 1.0);
    let act = act_of(&actor);
    actor.perform(&mut bill, Cue::again(MascotState::Done, 1.4), 1.4);
    assert_ne!(act_of(&actor), act);
}
