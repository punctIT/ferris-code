use super::*;
use crate::mascot::MascotState;
use crate::mascot::animation::acts::{self, Act};
use crate::mascot::animation::pose::blend::blend;
use crate::mascot::model::scene::camera::view_proj;
use crate::mascot::render::gpu::pipeline::{MAX_BLOBS, MAX_PARTS};

fn all_acts() -> Vec<(Act, f32)> {
    MascotState::ALL
        .into_iter()
        .flat_map(|s| acts::for_state(s).iter().map(move |a| (*a, s.direction())))
        .collect()
}

fn check(s: &Scene, what: &str) {
    assert!(s.parts.len() >= 1 + 2 + 2 * 5 + 6 * 3, "{what}");
    assert!(s.parts.len() <= MAX_PARTS, "{what}: {}", s.parts.len());
    assert!(s.blobs.len() <= MAX_BLOBS, "{what}: {}", s.blobs.len());
    assert!(s.anchors.prop.is_finite(), "{what}");
    for part in &s.parts {
        assert!(part.model.is_finite(), "{what}");
        assert!(part.normal.is_finite(), "{what}: {part:?}");
    }
}

#[test]
fn every_act_builds_a_scene() {
    for (act, dir) in all_acts() {
        for i in 0..=120 {
            let t = act.secs() * i as f32 / 120.0;
            check(&scene(&act.pose(t, dir)), &format!("{act:?} at {t}"));
        }
    }
}

#[test]
fn every_change_of_act_builds_a_scene() {
    for (a, dir) in all_acts() {
        for (b, _) in all_acts() {
            for i in 0..=8 {
                let k = i as f32 / 8.0;
                let from = a.pose(a.secs() * 0.6, dir);
                let mix = blend(&from, b.pose(k * 0.5, dir), k, false);
                check(&scene(&mix), &format!("{a:?} to {b:?} at {k}"));
            }
        }
    }
}

#[test]
fn he_stays_on_stage() {
    let vp = view_proj();
    for (act, dir) in all_acts() {
        for i in 0..=60 {
            let t = act.secs() * i as f32 / 60.0;
            for part in &scene(&act.pose(t, dir)).parts {
                let c = vp * part.model.w_axis;
                let (x, y) = (c.x / c.w, c.y / c.w);
                assert!(x.abs() < 1.0 && y.abs() < 1.0, "{act:?} at {t}: {x} {y}");
            }
        }
    }
}
