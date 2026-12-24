use glam::vec3;

use crate::mascot::animation::pose::{Fx, Hold, Pose, Prop, PropKind, beat, side};
use crate::mascot::motion::math::{TAU, bump, mix, nrm, sstep, window};

fn asleep(t: f32, rate: f32, p: &mut Pose) -> f32 {
    let br = (t * TAU * rate).sin();
    p.body.y = -0.1 + 0.012 * br;
    p.body.sq = 1.0 + 0.025 * br;
    p.body.pitch = 0.06;
    p.body.yaw = -0.3;
    p.spread = 0.95;
    for (c, claw) in p.claw.iter_mut().enumerate() {
        let s = side(c);
        claw.w = vec3(s * 0.72, -0.08, 0.7);
        claw.d = nrm(vec3(-s * 0.7, -0.1, 0.6));
        claw.open = 0.05;
    }
    p.look(0.0, 0.3, 0.1);
    p.mouth = 0.1;
    br
}

pub fn nap(t: f32, p: &mut Pose) {
    asleep(t, 0.25, p);
    p.tap[4] = 0.06 * bump(t.rem_euclid(7.0), 5.0, 5.25);
    p.fx = Fx::Zzz;
}

pub fn nightcap(t: f32, p: &mut Pose) {
    let br = asleep(t, 0.22, p);
    p.body.roll = 0.07 + 0.02 * br;
    p.body.yaw = -0.16;
    p.props.push(
        Prop::new(
            PropKind::Nightcap { sway: br },
            Hold::Body,
            vec3(-0.12, 0.62, 0.1),
        )
        .turned(0.1, 0.0, 0.14),
    );
    p.mouth = 0.18 + 0.12 * br;
    p.claw[1].open = 0.05 + 0.25 * bump(t.rem_euclid(6.0), 4.0, 4.6);
    p.fx = Fx::Zzz;
}

pub fn dream(t: f32, p: &mut Pose) {
    asleep(t, 0.25, p);
    let run = window(t.rem_euclid(5.2), 2.8, 4.9, 0.3);
    for (i, tap) in p.tap.iter_mut().enumerate() {
        *tap = 0.075 * run * (t * 12.0 + i as f32 * 1.9).sin().max(0.0);
    }
    p.body.roll = 0.025 * (t * 12.0).sin() * run;
    p.claw[0].open = 0.05 + 0.2 * run * beat(t, 2.0).max(0.0);
    p.mouth = 0.15 + 0.35 * run;
    p.fx = Fx::Dream;
}

pub fn snore(t: f32, p: &mut Pose) {
    const LOOP: f32 = 12.0;
    const POP: f32 = 9.0;
    asleep(t, 0.25, p);
    let t = t.rem_euclid(LOOP);
    let u = t * 0.25;
    let grow = 0.5 + 0.5 * (u * TAU - 1.2).sin();
    let last = sstep(POP - 1.6, POP, t);
    let size = if t < POP { mix(grow, 1.15, last) } else { 0.0 };
    let startled = window(t, POP, POP + 1.7, 0.16);
    p.body.y += 0.12 * startled;
    p.hop((t - POP + 0.08) / 0.5, 0.12);
    p.look(
        0.6 * beat(t - POP, 0.9) * startled,
        mix(0.3, -0.1, startled),
        mix(0.1, 1.15, startled),
    );
    p.mouth = mix(0.12 + 0.25 * grow, 0.7, startled);
    p.fx = Fx::Snot {
        size,
        pop: (t - POP) / 0.35,
    };
}
