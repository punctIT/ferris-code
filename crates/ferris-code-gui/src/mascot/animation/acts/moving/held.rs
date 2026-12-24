use glam::vec3;

use crate::mascot::animation::pose::{Fx, Hold, Pose, Prop, PropKind, beat, side};
use crate::mascot::motion::math::{PI, TAU, bump, frac, mix, nrm, sstep};

fn aloft(lift: f32, p: &mut Pose) {
    p.body.y = lift;
    p.air = lift;
    p.spread = 0.82;
    p.body.sq = 1.05;
}

pub fn flail(t: f32, p: &mut Pose) {
    aloft(0.3 + 0.025 * (t * 4.2).sin(), p);
    p.body.roll = 0.14 * (t * 2.4).sin();
    p.body.yaw = -0.08 + 0.06 * (t * 1.3).sin();
    for (i, tap) in p.tap.iter_mut().enumerate() {
        *tap = 0.07 * (t * 13.0 + i as f32 * 1.7).sin();
    }
    for (c, claw) in p.claw.iter_mut().enumerate() {
        let s = side(c);
        let flail = (t * 9.0 + c as f32 * PI).sin();
        claw.w = vec3(s * 1.08, 0.6 + 0.06 * flail, 0.38);
        claw.d = nrm(vec3(s * (0.25 + 0.35 * flail), 1.0, 0.2));
        claw.open = 0.35 + 0.35 * (t * 11.0 + c as f32).sin().max(0.0);
    }
    for (e, eye) in p.eye.iter_mut().enumerate() {
        eye.open = 1.15;
        eye.pitch = -0.25;
        eye.yaw = 0.25 * (t * 3.1 + e as f32).sin();
    }
    p.mouth = 0.9;
    p.fx = Fx::Alert { hop: 0.0 };
}

pub fn balloons(t: f32, p: &mut Pose) {
    let swing = beat(t, 0.45);
    aloft(0.3 + 0.04 * (t * 2.1).sin(), p);
    p.body.roll = 0.13 * swing;
    p.body.yaw = -0.12 + 0.12 * beat(t, 0.2);
    for (i, tap) in p.tap.iter_mut().enumerate() {
        *tap = 0.05 * (t * 3.4 + i as f32 * 1.1).sin();
    }
    for c in 0..2 {
        let s = side(c);
        p.claw[c].w = vec3(s * 0.98, 0.58, 0.36);
        p.claw[c].d = nrm(vec3(-s * 0.05, 1.0, 0.15));
        p.claw[c].open = 0.1;
    }
    let strings = [(0, 0, 0.16, 0.0), (1, 1, -0.16, 0.0), (1, 2, 0.34, -0.12)];
    for (i, (claw, hue, lean, drop)) in strings.into_iter().enumerate() {
        let sway = (t * 1.7 + i as f32 * 1.4).sin();
        p.props.push(
            Prop::new(
                PropKind::Balloon { hue, sway },
                Hold::Grip(claw),
                vec3(0.0, drop, -0.04 * i as f32),
            )
            .turned(0.0, 0.0, -lean - 0.16 * swing),
        );
    }
    p.look(
        0.4 * swing,
        mix(-0.6, 0.45, sstep(-0.3, 0.3, beat(t, 0.25))),
        1.05,
    );
    p.blink(t, 2.8);
    p.mouth = 0.9;
}

pub fn swim(t: f32, p: &mut Pose) {
    let ph = frac(t / 1.25);
    let pull = sstep(0.0, 0.42, ph);
    let glide = sstep(0.5, 1.0, ph);
    let sweep = pull - glide;
    aloft(0.32 + 0.09 * bump(ph, 0.1, 0.8), p);
    p.body.pitch = 0.16 - 0.14 * bump(ph, 0.1, 0.7);
    p.body.yaw = -0.3 + 0.08 * (t * 0.9).sin();
    p.body.roll = 0.05 * (t * 1.8).sin();
    for (c, claw) in p.claw.iter_mut().enumerate() {
        let s = side(c);
        claw.w = vec3(s * 0.62, 0.22, 0.78).lerp(vec3(s * 1.2, 0.12, 0.2), sweep)
            + vec3(0.0, 0.16 * bump(ph, 0.5, 1.0), 0.0);
        claw.d = nrm(vec3(-s * 0.25, 0.25, 0.95).lerp(vec3(s * 0.85, 0.2, -0.45), sweep));
        claw.open = mix(0.12, 0.6, sweep);
    }
    for (i, tap) in p.tap.iter_mut().enumerate() {
        *tap = 0.1 * (t * TAU * 1.6 + i as f32 * PI).sin();
    }
    p.look(0.2, -0.1, mix(1.05, 0.4, bump(ph, 0.05, 0.5)));
    p.mouth = 0.15 + 0.7 * bump(ph, 0.35, 0.9);
    p.fx = Fx::Bubbles;
}

pub fn hero(t: f32, p: &mut Pose) {
    let launch = sstep(0.0, 0.4, t);
    aloft(0.36 + 0.035 * (t * 3.0).sin(), p);
    p.body.yaw = -0.92 * launch + 0.05 * (t * 1.7).sin();
    p.body.pitch = 0.2 * launch;
    p.body.roll = 0.05 * (t * 2.3).sin();
    p.claw[0].w = vec3(-0.78, 0.24, 0.8);
    p.claw[0].d = nrm(vec3(0.2, 0.42, 0.95));
    p.claw[0].open = 0.03;
    p.claw[1].w = vec3(1.02, -0.1, 0.12);
    p.claw[1].d = nrm(vec3(-0.45, -0.1, -0.7));
    p.claw[1].open = 0.05;
    for (i, tap) in p.tap.iter_mut().enumerate() {
        *tap = -0.05 + 0.02 * (t * 14.0 + i as f32).sin();
    }
    p.props.push(
        Prop::new(
            PropKind::Cape {
                flutter: (t * 8.0).sin(),
            },
            Hold::Body,
            vec3(0.0, 0.52, -0.42),
        )
        .turned(
            0.05 * (t * 8.0 + 1.0).sin(),
            0.0,
            -0.85 + 0.06 * (t * 5.0).sin(),
        ),
    );
    p.look(0.25, -0.15, 0.82);
    p.mouth = 0.75;
    p.fx = Fx::Wind { dir: -1.0 };
}
