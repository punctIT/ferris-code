use glam::vec3;

use crate::mascot::animation::pose::{Claw, Fx, Hold, Lamp, Pose, Prop, PropKind, beat};
use crate::mascot::motion::math::{TAU, bump, clamp, frac, mix, nrm, sstep, wander, window};

pub fn ponder(t: f32, p: &mut Pose) {
    p.body.yaw = -0.42 + 0.22 * (t * 0.9).sin();
    p.body.roll = 0.1 * (t * 1.1).sin();
    p.body.y = 0.035 * (t * 2.2).sin().abs();
    p.body.sq = 1.0 + 0.02 * (t * 2.2).sin();
    let tap = beat(t, 1.6).max(0.0);
    p.claw[1] = Claw {
        w: vec3(0.9, 0.45 + 0.03 * tap, 0.15),
        d: nrm(vec3(-0.7, 0.6, -0.1)),
        open: 0.15 + 0.4 * tap,
        roll: 0.0,
    };
    p.claw[0] = Claw {
        w: vec3(-1.12, 0.22, 0.42),
        d: nrm(vec3(0.25, 1.0, 0.45)),
        open: 0.35 + 0.08 * (t * 1.3).sin(),
        roll: 0.0,
    };
    for (e, eye) in p.eye.iter_mut().enumerate() {
        eye.pitch = -0.8 + 0.25 * wander(t * 0.9, e as f32 + 3.0);
        eye.yaw = 0.5 + 0.5 * wander(t * 0.7, e as f32 + 7.0);
    }
    p.blink(t, 3.1);
    p.tap[0] = 0.07 * beat(t, 1.9).max(0.0);
    p.mouth = 0.12;
    p.fx = Fx::Think;
}

pub fn pace(t: f32, p: &mut Pose) {
    const RATE: f32 = TAU / 4.0;
    let speed = (t * RATE).cos();
    let heading = clamp(speed * 2.2, -1.0, 1.0);
    p.body.x = 0.36 * (t * RATE).sin();
    p.body.yaw = 0.62 * heading;
    p.body.y = 0.025 * (t * 9.0).sin().abs() * speed.abs();
    p.body.roll = -0.05 * heading;
    p.sidestep(t, speed, 2.4);

    let tap = beat(t, 1.3).max(0.0);
    p.grab(
        1,
        vec3(0.24, -0.06 + 0.03 * tap, 0.95),
        vec3(-0.75, 0.3, 0.2),
        0.12 + 0.12 * tap,
    );
    p.claw[0] = Claw {
        w: vec3(-1.02, 0.02, 0.0),
        d: nrm(vec3(-0.25, 0.5, -0.8)),
        open: 0.2,
        roll: 0.0,
    };
    p.look(0.35 * heading, -0.55 + 0.2 * (t * 1.1).sin(), 0.85);
    p.blink(t, 2.9);
    p.mouth = 0.1;
    p.fx = Fx::Questions;
}

pub fn read(t: f32, p: &mut Pose) {
    const PAGE: f32 = 3.0;
    let ph = t.rem_euclid(PAGE);
    let flip = sstep(2.3, 2.85, ph);
    let turning = window(ph, 2.05, 3.0, 0.2);
    p.body.yaw = -0.3 + 0.05 * (t * 0.8).sin();
    p.breathe(t, 1.7, 0.012);
    p.body.pitch = 0.07;
    let at = vec3(0.0, -0.05 + 0.012 * (t * 1.7).sin(), 1.12);
    let page = if flip > 0.0 && flip < 1.0 { flip } else { 0.0 };
    p.props
        .push(Prop::new(PropKind::Book { flip: page }, Hold::Body, at).turned(0.3, 0.0, 0.0));
    p.grab(0, at + vec3(-0.44, -0.02, -0.1), vec3(0.45, 0.1, 0.7), 0.2);
    let lift = bump(turning, 0.0, 1.0);
    p.grab(
        1,
        at + vec3(
            0.44 - 0.4 * flip * turning,
            -0.02 + 0.26 * turning + 0.1 * lift,
            -0.1,
        ),
        vec3(-0.45, 0.1 + 0.3 * turning, 0.7),
        0.2 + 0.15 * turning,
    );
    let line = frac(t / 0.95);
    let scan = if line < 0.82 {
        mix(-0.75, 0.75, line / 0.82)
    } else {
        mix(0.75, -0.75, (line - 0.82) / 0.18)
    };
    p.look(scan, 0.55 + 0.25 * ph / PAGE, 0.88);
    p.blink(t + 0.6, 3.0);
    p.mouth = 0.14 + 0.1 * (t * 7.0).sin().max(0.0);
    p.tap[5] = 0.06 * beat(t, 0.8).max(0.0);
}

pub fn idea(t: f32, p: &mut Pose) {
    const SPARK: f32 = 1.9;
    let lit = sstep(SPARK, SPARK + 0.12, t) * (1.0 - sstep(5.3, 5.6, t));
    let muse = 1.0 - sstep(SPARK - 0.1, SPARK + 0.1, t);
    p.body.yaw = mix(-0.1, -0.36 + 0.1 * (t * 1.4).sin(), muse);
    p.body.roll = 0.1 * (t * 1.6).sin() * muse;
    p.breathe(t, 2.0, 0.014);
    p.hop((t - SPARK) / 0.75, 0.3);
    if t > SPARK + 0.8 {
        p.body.y += 0.05 * beat(t, 1.5).abs() * lit;
    }
    let pop = sstep(SPARK - 0.05, SPARK + 0.2, t);
    let over = 1.0 + 0.35 * bump(t, SPARK + 0.05, SPARK + 0.4);
    if pop > 0.0 {
        let flicker = if t < SPARK + 0.5 && frac(t * 9.0) < 0.35 {
            0.4
        } else {
            1.0
        };
        p.props.push(
            Prop::new(
                PropKind::Bulb { lit: lit * flicker },
                Hold::Body,
                vec3(0.0, 1.16 + 0.03 * (t * 2.6).sin(), 0.1),
            )
            .sized(pop * over),
        );
    }
    let up = sstep(SPARK, SPARK + 0.25, t);
    let scratch = beat(t, 2.4) * muse;
    p.claw[1].w = vec3(0.92, 0.42 + 0.03 * scratch, 0.2).lerp(vec3(1.05, 0.55, 0.3), up);
    p.claw[1].d = nrm(vec3(-0.7, 0.6, -0.1).lerp(vec3(-0.1, 1.0, 0.1), up));
    p.claw[1].open = mix(0.2 + 0.2 * scratch, 0.04, up);
    p.claw[0].w = vec3(-1.08, 0.2, 0.42).lerp(vec3(-1.12, 0.45, 0.4), up);
    p.claw[0].open = mix(0.3, 0.7, up);
    p.look(
        0.35 * (t * 2.1).sin() * muse,
        mix(-0.5, -0.8, muse),
        mix(1.18, 0.9, muse),
    );
    p.blink(t, 2.7);
    p.mouth = mix(1.0, 0.1, muse);
    p.lamp = Lamp {
        at: vec3(0.0, 1.2, 0.3),
        color: vec3(1.0, 0.8, 0.35),
        power: 0.55 * lit,
    };
    p.fx = if muse > 0.5 {
        Fx::Think
    } else {
        Fx::Shine { power: lit }
    };
}
