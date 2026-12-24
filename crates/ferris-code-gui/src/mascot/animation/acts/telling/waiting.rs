use glam::vec3;

use crate::mascot::animation::pose::{Claw, Fx, Hold, Impact, Pose, Prop, PropKind, beat};
use crate::mascot::motion::math::{PI, bump, frac, mix, nrm, sstep, window};

pub fn hop(t: f32, p: &mut Pose) {
    let ph = frac(t / 1.5);
    let (mut y, mut sq, mut air) = (0.0, 1.0, 0.0);
    if ph < 0.14 {
        let k = ph / 0.14;
        y = -0.045 * (k * PI).sin();
        sq = 1.0 - 0.09 * (k * PI).sin();
    } else if ph < 0.44 {
        let k = (ph - 0.14) / 0.3;
        y = 0.22 * 4.0 * k * (1.0 - k);
        sq = 1.06;
        air = y;
    } else if ph < 0.58 {
        let k = (ph - 0.44) / 0.14;
        y = -0.035 * (k * PI).sin();
        sq = 1.0 - 0.08 * (k * PI).sin();
    }
    p.body.y = y;
    p.body.sq = sq;
    p.air = air;
    p.body.yaw = -0.12 + 0.05 * (t * 0.9).sin();
    let w = beat(t, 1.4);
    p.claw[1] = Claw {
        w: vec3(1.05, 0.56, 0.4),
        d: nrm(vec3(0.6 * w, 1.0, 0.2)),
        open: 0.3 + 0.35 * beat(t, 2.8).max(0.0),
        roll: 0.3 * w,
    };
    p.look(0.0, -0.3, 1.1);
    p.mouth = 0.85;
    p.fx = Fx::Alert { hop: y.max(0.0) };
}

pub fn sign(t: f32, p: &mut Pose) {
    let wag = beat(t, 0.9);
    let shove = bump(frac(t / 2.0), 0.0, 0.3);
    p.body.yaw = -0.1 + 0.05 * wag;
    p.body.roll = 0.05 * wag;
    p.breathe(t, 2.4, 0.014);
    p.body.y += 0.06 * shove;
    p.claw[1] = Claw {
        w: vec3(1.0, 0.46 + 0.1 * shove, 0.42),
        d: nrm(vec3(-0.05 + 0.06 * wag, 1.0, 0.2)),
        open: 0.16,
        roll: 0.0,
    };
    p.props.push(
        Prop::new(PropKind::Sign, Hold::Grip(1), vec3(0.0, 0.0, 0.0)).turned(
            0.08,
            0.1,
            -0.13 * wag,
        ),
    );
    let point = 0.05 * beat(t, 1.8);
    p.claw[0] = Claw {
        w: vec3(-1.1, 0.28 + point, 0.48),
        d: nrm(vec3(-0.1, 0.95, 0.35)),
        open: 0.4 + 4.0 * point,
        roll: 0.0,
    };
    let glance = window(t.rem_euclid(3.0), 1.7, 2.6, 0.15);
    p.look(0.8 * glance, -0.15 - 0.55 * glance, 1.08);
    p.blink(t, 2.6);
    p.mouth = 0.65 + 0.2 * wag;
}

pub fn bell(t: f32, p: &mut Pose) {
    const EVERY: f32 = 1.5;
    let ph = t.rem_euclid(EVERY);
    let ringing = (-2.6 * ph).exp();
    let swing = (ph * 21.0).sin() * ringing;
    let hit = bump(ph, 0.0, 0.3);
    p.body.yaw = -0.14;
    p.body.roll = 0.05 * swing;
    p.body.y = 0.05 * hit + 0.01 * (t * 2.0).sin();
    p.body.sq = 1.0 + 0.03 * hit;
    p.claw[1] = Claw {
        w: vec3(1.02, 0.5, 0.42),
        d: nrm(vec3(0.12 + 0.3 * swing, 1.0, 0.2)),
        open: 0.14,
        roll: 0.0,
    };
    p.props.push(
        Prop::new(
            PropKind::Bell { swing: -swing },
            Hold::Grip(1),
            vec3(0.0, 0.02, 0.0),
        )
        .turned(0.0, 0.0, -2.05 - 0.6 * swing),
    );
    p.claw[0].w = vec3(-1.05, 0.2, 0.5);
    p.claw[0].d = nrm(vec3(-0.35, 0.8, 0.5));
    p.look(0.25, -0.25, mix(1.0, 1.15, hit));
    p.blink(t + 0.7, 3.0);
    p.mouth = 0.55 + 0.4 * hit;
    p.fx = Fx::Rings { age: ph };
}

pub fn knock(t: f32, p: &mut Pose) {
    const LOOP: f32 = 2.4;
    const TAPS: [f32; 3] = [0.35, 0.68, 1.01];
    let ph = t.rem_euclid(LOOP);
    let near = sstep(0.0, 0.5, t);
    let listen = window(ph, 1.35, 2.3, 0.2);
    p.body.z = 0.42 * near;
    p.body.pitch = 0.13 * near;
    p.body.yaw = -0.08 + 0.18 * listen;
    p.body.roll = -0.13 * listen;
    p.breathe(t, 2.1, 0.01);
    let touch = vec3(0.52, 0.42, 1.32);
    let press = TAPS
        .iter()
        .map(|at| bump(ph, at - 0.12, at + 0.12))
        .fold(0.0, f32::max);
    let back = 0.2 * (1.0 - press) + 0.08 * listen;
    p.grab(
        1,
        touch - vec3(-0.12, 0.05, 1.0) * back,
        vec3(-0.18, 0.5, 0.85),
        0.08,
    );
    p.claw[0].w = vec3(-1.02, 0.14, 0.5);
    p.claw[0].d = nrm(vec3(0.3, 0.85, 0.45));
    p.look(0.12 - 0.3 * listen, -0.25, 1.12);
    p.blink(t, 2.4);
    p.mouth = mix(0.5, 0.18, listen);
    let cycle = (t / LOOP).floor();
    let ripples = TAPS
        .iter()
        .enumerate()
        .filter(|(_, at)| ph >= **at && ph - **at < 0.6)
        .map(|(i, at)| Impact {
            id: cycle * 3.0 + i as f32,
            age: ph - at,
            at: touch,
        })
        .collect();
    p.fx = Fx::Ripples(ripples);
}
