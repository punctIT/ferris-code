use glam::vec3;

use crate::mascot::animation::pose::{Fx, Gait, GaitDir, Hold, Pose, Prop, PropKind, beat, side};
use crate::mascot::model::props::CRATE_HALF;
use crate::mascot::motion::math::{PI, TAU, bump, frac, nrm, sstep};

fn stride(t: f32, rate: f32, dir: f32, p: &mut Pose) -> f32 {
    let step = t * rate;
    p.body.yaw = -0.06 * dir;
    p.gait = Some(Gait {
        phase: step,
        amp: 0.13,
        dir: GaitDir::Side,
        sign: dir,
        lift: 0.11,
    });
    p.body.y = 0.028 * (step * TAU).sin().abs();
    p.body.roll = 0.05 * (step * TAU).sin();
    p.body.sq = 1.0 + 0.015 * (step * TAU * 2.0).sin();
    p.look(0.75 * dir, 0.05, 1.0);
    p.blink(t, 3.7);
    p.mouth = 0.55;
    step
}

pub fn scuttle(t: f32, dir: f32, p: &mut Pose) {
    let step = stride(t, 1.9, dir, p);
    for (c, claw) in p.claw.iter_mut().enumerate() {
        let swing = (step * TAU + c as f32 * PI).sin();
        claw.w.y += 0.05 * swing;
        claw.w.z += 0.04 * swing;
        claw.open = 0.4 + 0.2 * (t * 2.3 + c as f32).sin();
    }
}

pub fn carry(t: f32, dir: f32, p: &mut Pose) {
    let step = stride(t, 2.1, dir, p);
    p.body.sq -= 0.05;
    let sway = (step * TAU).sin();
    let low = vec3(-0.02 * sway, 0.95, 0.12);
    let tilt = -0.05 * sway;
    p.props
        .push(Prop::new(PropKind::Crate, Hold::Body, low).turned(0.0, 0.2, tilt));
    p.props.push(
        Prop::new(
            PropKind::Crate,
            Hold::Body,
            low + vec3(-0.05 * sway * dir, CRATE_HALF * 1.72, 0.0),
        )
        .turned(0.0, -0.25, 2.4 * tilt)
        .sized(0.72),
    );
    for c in 0..2 {
        let s = side(c);
        p.grab(
            c,
            low + vec3(s * 0.27, -0.06, 0.06),
            vec3(-s * 0.55, 0.8, 0.05),
            0.4,
        );
    }
    let strain = bump(frac(t / 2.6), 0.0, 0.3);
    p.look(0.6 * dir, -0.35 - 0.3 * strain, 1.0 - 0.45 * strain);
    p.mouth = 0.2 + 0.3 * strain;
}

pub fn skip(t: f32, dir: f32, p: &mut Pose) {
    stride(t, 1.5, dir, p);
    let ph = frac(t * 1.5);
    p.body.y = 0.0;
    p.body.roll = -0.09 * dir * beat(t, 0.75);
    p.hop(ph, 0.24);
    let up = bump(ph, 0.2, 0.85);
    for (c, claw) in p.claw.iter_mut().enumerate() {
        let s = side(c);
        claw.w = vec3(s * (1.18 - 0.06 * up), 0.18 + 0.36 * up, 0.42);
        claw.d = nrm(vec3(s * (0.55 - 0.45 * up), 1.0, 0.25));
        claw.open = 0.2 + 0.5 * up;
    }
    p.look(0.6 * dir, -0.2, 1.0 - 0.55 * up);
    p.mouth = 0.7 + 0.3 * up;
}

pub fn skate(t: f32, dir: f32, p: &mut Pose) {
    const DECK: f32 = 0.2;
    let trick = (t.rem_euclid(4.0) - 2.6) / 0.95;
    let pushing = 1.0 - sstep(1.4, 1.8, t.rem_euclid(4.0));
    p.spread = 0.74;
    p.body.yaw = 0.22 * dir;
    p.body.roll = -0.08 * dir + 0.03 * (t * 2.2).sin();
    p.hop(trick, 0.42);
    let jump = p.air;
    p.air = 0.0;
    p.body.y += DECK - 0.02 + 0.012 * (t * 11.0).sin();
    p.tap = [DECK + jump; 6];
    let push = beat(t, 1.1).max(0.0) * pushing;
    let kick = if dir > 0.0 { 2 } else { 5 };
    p.tap[kick] = DECK * (1.0 - push) + jump;
    let spin = if (0.25..0.8).contains(&trick) {
        sstep(0.25, 0.8, trick) * TAU
    } else {
        0.0
    };
    p.props.push(
        Prop::new(
            PropKind::Skateboard {
                spin: t * 9.0 * dir,
            },
            Hold::Ground,
            vec3(0.0, jump * 0.94, 0.0),
        )
        .turned(spin, 0.0, 0.16 * dir * bump(trick, 0.1, 0.45)),
    );
    let balance = (t * 2.2).sin();
    for (c, claw) in p.claw.iter_mut().enumerate() {
        let s = side(c);
        claw.w = vec3(s * 1.3, 0.22 + 0.1 * balance * s + 0.3 * jump, 0.3);
        claw.d = nrm(vec3(s * 0.75, 0.75 + jump, 0.2));
        claw.open = 0.35 + 0.7 * jump;
    }
    p.look(0.7 * dir, 0.0, 1.0 + 0.3 * jump);
    p.blink(t, 3.3);
    p.mouth = 0.6 + 0.9 * jump;
    p.fx = Fx::Wind { dir };
}
