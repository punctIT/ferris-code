use glam::vec3;

use crate::mascot::animation::pose::{
    Claw, Fx, Gait, GaitDir, Hold, Lamp, Pose, Prop, PropKind, beat, side,
};
use crate::mascot::motion::math::{PI, TAU, back_out, bump, mix, nrm, sstep};

pub const LOOP: f32 = 3.4;

pub fn flip(t: f32, p: &mut Pose) {
    let ph = t.rem_euclid(LOOP);
    let y;
    let (mut sq, mut spin, mut air) = (1.0, 0.0, 0.0);
    if ph < 0.3 {
        let k = ph / 0.3;
        y = -0.07 * (k * PI / 2.0).sin();
        sq = 1.0 - 0.12 * (k * PI / 2.0).sin();
    } else if ph < 1.0 {
        let k = (ph - 0.3) / 0.7;
        y = -0.07 * (1.0 - k) * (1.0 - k) + 0.6 * 4.0 * k * (1.0 - k);
        sq = 1.08;
        spin = sstep(0.05, 0.95, k) * TAU;
        air = y.max(0.0);
    } else if ph < 1.25 {
        let k = (ph - 1.0) / 0.25;
        y = -0.06 * (k * PI).sin();
        sq = 1.0 - 0.12 * (k * PI).sin();
    } else {
        let k = ph - 1.25;
        p.body.x = 0.1 * beat(k, 0.9);
        p.body.roll = 0.08 * beat(k, 1.8);
        y = 0.03 * beat(k, 1.8).abs();
        p.gait = Some(Gait {
            phase: t * 3.0,
            amp: 0.05,
            dir: GaitDir::Side,
            sign: if (k * TAU * 0.9).cos() >= 0.0 {
                1.0
            } else {
                -1.0
            },
            lift: 0.07,
        });
    }
    p.body.y = y;
    p.body.sq = sq;
    p.air = air;
    p.body.yaw = -0.18 + spin;
    for (c, claw) in p.claw.iter_mut().enumerate() {
        let s = side(c);
        let pump = (t * TAU * 2.2 + c as f32 * PI).sin();
        claw.w = vec3(s * 1.05, 0.52 + 0.05 * pump, 0.4);
        claw.d = nrm(vec3(s * 0.15, 1.0, 0.2));
        claw.open = 0.25 + 0.5 * (t * TAU * 4.4 + c as f32 * 1.3).sin().max(0.0);
    }
    for (e, eye) in p.eye.iter_mut().enumerate() {
        eye.open = 0.45;
        eye.yaw = 0.3 * (t * 6.0 + e as f32 * 2.0).sin();
        eye.pitch = -0.2;
    }
    p.mouth = 1.0;
    let age = ph - 0.62;
    p.fx = Fx::Party {
        age: if age >= 0.0 { age } else { age + LOOP },
        id: ((t - 0.62) / LOOP).floor(),
    };
}

pub fn trophy(t: f32, p: &mut Pose) {
    let ph = t.rem_euclid(LOOP);
    let lift = back_out((ph - 0.25) / 0.45) * (1.0 - sstep(LOOP - 0.25, LOOP, ph));
    let proud = sstep(0.6, 0.8, ph) * (1.0 - sstep(LOOP - 0.3, LOOP - 0.1, ph));
    p.hop((ph - 0.12) / 0.75, 0.3);
    p.body.yaw = -0.14 + 0.18 * beat(ph, 0.6) * proud;
    p.body.roll = 0.06 * beat(ph, 1.2) * proud;
    p.body.y += 0.035 * beat(ph, 1.2).abs() * proud;
    p.body.pitch = -0.08 * lift;
    let at = vec3(0.0, mix(-0.1, 0.78, lift), mix(0.95, 0.42, lift));
    p.props
        .push(Prop::new(PropKind::Trophy, Hold::Body, at).turned(0.0, 0.25 * beat(ph, 0.6), 0.0));
    for c in 0..2 {
        let s = side(c);
        p.grab(
            c,
            at + vec3(s * 0.24, 0.12, 0.02),
            vec3(-s * 0.62, mix(0.4, 0.75, lift), 0.15),
            0.3,
        );
    }
    p.look(0.0, mix(0.0, -0.7, proud), mix(1.05, 0.42, proud));
    p.mouth = 1.0;
    p.lamp = Lamp {
        at: at + vec3(0.0, 0.3, 0.3),
        color: vec3(1.0, 0.78, 0.3),
        power: 0.4 * proud,
    };
    p.fx = Fx::Shine { power: proud };
}

pub fn shades(t: f32, p: &mut Pose) {
    let ph = t.rem_euclid(LOOP);
    let drop = sstep(0.15, 0.7, ph);
    let cool = sstep(0.75, 1.0, ph) * (1.0 - sstep(LOOP - 0.25, LOOP, ph));
    p.body.yaw = mix(-0.2, 0.16, cool);
    p.body.roll = -0.12 * cool;
    p.body.pitch = -0.1 * cool;
    p.body.y = 0.02 * beat(ph, 1.6).abs() * cool - 0.04 * bump(ph, 0.66, 0.86);
    p.body.sq = 1.0 - 0.05 * bump(ph, 0.66, 0.86);
    let rest = vec3(0.0, 0.25, 0.8);
    p.props.push(
        Prop::new(
            PropKind::Shades,
            Hold::Body,
            rest + vec3(0.0, 1.15 * (1.0 - drop) * (1.0 - drop), 0.06 * (1.0 - drop)),
        )
        .turned(-0.12, 0.0, 0.5 * (1.0 - drop))
        .sized(back_out(ph / 0.2)),
    );
    let nudge = bump(ph, 1.0, 1.45);
    p.claw[1] = Claw {
        w: vec3(0.95, 0.3, 0.6).lerp(vec3(0.68, 0.24, 0.78), nudge),
        d: nrm(vec3(-0.35, 0.95, 0.3).lerp(vec3(-0.55, 0.55, 0.35), nudge)),
        open: mix(0.75, 0.2, nudge),
        roll: 0.0,
    };
    p.claw[0] = Claw {
        w: vec3(-1.05, -0.02, 0.45),
        d: nrm(vec3(0.75, 0.25, 0.4)),
        open: 0.15,
        roll: 0.0,
    };
    p.look(0.0, -0.4 * (1.0 - drop), 1.0);
    p.tap[1] = 0.08 * beat(ph, 1.6).max(0.0) * cool;
    p.mouth = mix(0.35, 0.8, cool);
    p.fx = Fx::Glint { age: ph - 1.35 };
}

pub fn popper(t: f32, p: &mut Pose) {
    const BANG: f32 = 0.6;
    let ph = t.rem_euclid(LOOP);
    let aim = sstep(0.0, 0.4, ph);
    let brace = bump(ph, 0.2, BANG);
    let kick = bump(ph, BANG, BANG + 0.3);
    let joy = sstep(BANG + 0.1, BANG + 0.3, ph) * (1.0 - sstep(LOOP - 0.3, LOOP, ph));
    p.body.yaw = -0.05 + 0.1 * beat(ph, 0.8) * joy;
    p.body.roll = -0.12 * kick + 0.07 * beat(ph, 1.6) * joy;
    p.body.y = 0.09 * beat(ph, 1.6).abs() * joy - 0.05 * brace;
    p.air = 0.6 * p.body.y.max(0.0);
    p.body.sq = 1.0 - 0.08 * brace + 0.05 * kick;
    p.claw[1] = Claw {
        w: vec3(1.12, 0.3, 0.45).lerp(vec3(1.02, 0.46 - 0.14 * kick, 0.45), aim),
        d: nrm(vec3(-0.3, 1.0, 0.2)),
        open: 0.2,
        roll: 0.0,
    };
    p.props.push(
        Prop::new(PropKind::Popper, Hold::Grip(1), vec3(0.0, 0.05, 0.0)).turned(
            0.1,
            0.0,
            0.42 + 0.2 * kick,
        ),
    );
    p.claw[0].w = vec3(-0.9, 0.3, 0.6).lerp(vec3(-1.06, 0.52, 0.4), joy);
    p.claw[0].d = nrm(vec3(0.5, 0.8, 0.1).lerp(vec3(-0.15, 1.0, 0.2), joy));
    p.claw[0].open = 0.2 + 0.5 * beat(ph, 3.2).max(0.0) * joy;
    p.look(0.2, -0.35, mix(1.0, 0.4, brace.max(joy)));
    p.mouth = mix(0.3, 1.0, joy);
    p.fx = Fx::Confetti {
        age: ph - BANG,
        id: (t / LOOP).floor(),
    };
}
