use glam::vec3;

use crate::mascot::animation::pose::{Fx, Gait, GaitDir, Hold, Lamp, Pose, Prop, PropKind, beat};
use crate::mascot::motion::math::{PI, TAU, bump, frac, hash1, mix, nrm, sstep, window};

pub fn lookout(t: f32, p: &mut Pose) {
    let cyc = t.rem_euclid(12.0);
    let turn = sstep(7.0, 9.4, cyc);
    p.body.yaw = -0.28 + 0.2 * (t * 0.45).sin() + turn * TAU;
    if cyc > 6.8 && cyc < 9.6 {
        p.gait = Some(Gait {
            phase: t * 2.6,
            amp: 0.08,
            dir: GaitDir::Turn,
            sign: 1.0,
            lift: 0.08,
        });
    }
    p.body.y = 0.016 * (t * 2.0).sin();
    p.body.sq = 1.0 + 0.012 * (t * 2.0).sin();
    let k = (t / 1.8).floor();
    let f = sstep(0.0, 0.12, frac(t / 1.8));
    p.look(
        mix(hash1(k - 1.0), hash1(k), f) * 2.0 - 1.0,
        (mix(hash1((k - 1.0) * 1.7), hash1(k * 1.7), f) * 2.0 - 1.0) * 0.6,
        1.0,
    );
    p.blink(t, 4.6);
    let wave = window(cyc, 3.0, 5.3, 0.4);
    let c = &mut p.claw[0];
    c.w = c.w.lerp(vec3(-1.1, 0.56, 0.42), wave);
    c.d = nrm(c.d.lerp(vec3(0.55 * beat(t, 1.6), 1.0, 0.25), wave));
    p.claw[1].open = 0.55 - 0.5 * (bump(cyc, 1.0, 1.3) + bump(cyc, 1.4, 1.7));
    p.claw[0].open = 0.55 - 0.5 * (bump(cyc, 10.5, 10.8) + bump(cyc, 10.9, 11.2));
    for (c, claw) in p.claw.iter_mut().enumerate() {
        claw.w.y += 0.02 * (t * 2.0 + c as f32).sin();
    }
    p.tap[3] = 0.08 * (bump(cyc, 10.0, 10.3) + bump(cyc, 10.4, 10.7));
}

pub fn gaming(t: f32, p: &mut Pose) {
    let win = window(t, 7.4, 9.5, 0.25);
    let play = 1.0 - win;
    let steer = 0.65 * (t * 1.9).sin() + 0.35 * (t * 4.3).sin();
    p.body.yaw = -0.14 + 0.1 * steer * play;
    p.body.roll = -0.13 * steer * play;
    p.body.x = 0.07 * steer * play;
    p.body.pitch = 0.05 * play;
    p.body.y = 0.012 * (t * 9.0).sin() * play;
    p.hop(frac((t - 7.4) / 0.7), 0.24 * win);

    let left = sstep(-0.2, 0.5, (t * 11.0).sin()) * play;
    let right = sstep(0.0, 0.5, (t * 17.0 + 1.0).sin()) * play;
    let pad = vec3(0.0, mix(-0.1, 0.02, win) + 0.012 * right, 1.04);
    p.props.push(
        Prop::new(PropKind::Gamepad { left, right }, Hold::Body, pad).turned(
            0.95,
            0.0,
            0.22 * steer * play,
        ),
    );
    for (c, press) in [left, right].into_iter().enumerate() {
        let s = if c == 1 { 1.0 } else { -1.0 };
        let drop = 0.35 * 0.22 * steer * play * s;
        p.grab(
            c,
            pad + vec3(s * 0.43, drop - 0.03 - 0.02 * press, 0.02),
            vec3(-s * 0.55, 0.12, 0.6),
            0.34 - 0.16 * press,
        );
    }

    p.look(0.5 * steer * play, 0.05 - 0.3 * win, 1.08 - 0.7 * win);
    p.blink(t, 5.3);
    p.mouth = mix(0.22 + 0.12 * (t * 5.0).sin().max(0.0), 1.0, win);

    let scene = (t * 1.3).floor();
    let color = [
        vec3(0.35, 0.6, 1.0),
        vec3(0.75, 0.4, 1.0),
        vec3(0.3, 0.9, 0.7),
    ][(hash1(scene) * 3.0) as usize % 3];
    p.lamp = Lamp {
        at: vec3(0.0, 0.25, 1.7),
        color,
        power: 0.42 + 0.1 * (t * 13.0).sin(),
    };
    p.fx = Fx::Score;
}

pub fn coffee(t: f32, p: &mut Pose) {
    let sip = window(t, 2.0, 4.3, 0.55) + window(t, 6.4, 8.3, 0.55);
    let sigh = window(t, 4.4, 6.0, 0.3) + window(t, 8.4, 9.8, 0.3);
    p.body.yaw = -0.24 + 0.05 * (t * 0.7).sin();
    p.breathe(t, 1.8, 0.014);
    p.body.y += 0.035 * sigh;
    p.body.pitch = -0.1 * sip;
    p.body.roll = 0.05 * sigh * (t * 2.4).sin();

    let rest = vec3(0.92, 0.42, 0.74);
    let lips = vec3(0.13, 0.15, 1.02);
    let at = rest.lerp(lips, sip) + vec3(0.0, 0.1 * bump(sip, 0.0, 1.0), 0.0);
    let reach = vec3(0.1, 0.85, 0.3).lerp(vec3(-0.85, 0.35, 0.3), sip);
    p.grab(1, at + vec3(mix(0.02, 0.16, sip), -0.05, 0.0), reach, 0.42);
    p.props
        .push(Prop::new(PropKind::Mug, Hold::Body, at).turned(
            -0.55 * sip,
            -0.5 * (1.0 - sip),
            0.0,
        ));
    p.claw[0].w = vec3(-1.05, 0.12, 0.45);
    p.claw[0].d = nrm(vec3(0.35, 0.8, 0.5));
    p.claw[0].open = 0.35 + 0.1 * (t * 1.4).sin();

    let drift = (t * 0.8).sin();
    let calm = 1.0 - (sip + sigh).min(1.0);
    p.look(
        0.45 * drift * calm + 0.2 * sip,
        0.3 * sip - 0.15 * sigh,
        mix(1.0, 0.18, (sip + sigh).min(1.0)),
    );
    p.blink(t, 3.7);
    p.mouth = mix(0.5, 0.05, sip) + 0.4 * sigh;
    p.fx = Fx::Steam;
}

pub fn music(t: f32, p: &mut Pose) {
    let pulse = (t * TAU).sin().abs();
    let sway = beat(t, 0.5);
    p.body.y = -0.05 * pulse + 0.02;
    p.body.sq = 1.0 - 0.05 * pulse;
    p.body.roll = 0.11 * sway;
    p.body.x = 0.08 * sway;
    p.body.yaw = -0.16 + 0.16 * beat(t, 0.25);
    p.props.push(Prop::new(
        PropKind::Headphones,
        Hold::Body,
        vec3(0.0, 0.0, 0.02),
    ));
    for (c, claw) in p.claw.iter_mut().enumerate() {
        let s = if c == 1 { 1.0 } else { -1.0 };
        let up = 0.5 + 0.5 * sway * s;
        claw.w = vec3(s * 1.22, 0.2 + 0.3 * up, 0.5);
        claw.d = nrm(vec3(s * (0.5 - 0.5 * up), 1.0, 0.35));
        claw.open = if frac(t + 0.5 * c as f32) < 0.3 {
            0.08
        } else {
            0.5
        };
    }
    let wink = window(t, 5.0, 7.0, 0.25);
    p.look(0.35 * sway, -0.1, mix(0.16, 1.05, wink));
    p.tap[0] = 0.09 * bump(frac(t), 0.0, 0.5);
    p.tap[3] = 0.09 * bump(frac(t + 0.5), 0.0, 0.5);
    p.mouth = 0.45 + 0.35 * (t * PI * 2.0).sin().max(0.0);
    p.fx = Fx::Notes;
}
