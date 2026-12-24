use glam::vec3;

use crate::mascot::animation::pose::{Claw, Fx, Hold, Pose, Prop, PropKind, beat, side};
use crate::mascot::motion::math::{PI, TAU, bump, clamp, mix, nrm, sstep, window};

const TRY: f32 = 4.0;

fn signal(ph: f32, found: f32, lost: f32) -> Fx {
    Fx::Signal {
        bars: 3.0 * clamp((ph - 0.3) / (found - 0.3), 0.0, 1.0),
        lost: clamp((ph - lost) / 0.3, 0.0, 1.0) * (1.0 - sstep(TRY - 0.25, TRY, ph)),
    }
}

pub fn unplugged(t: f32, p: &mut Pose) {
    let ph = t.rem_euclid(TRY);
    let push = sstep(0.8, 1.2, ph) * (1.0 - sstep(1.95, 2.07, ph));
    let strain = window(ph, 1.15, 2.0, 0.1);
    let pop = bump(ph, 1.95, 2.65);
    let puzzled = window(ph, 2.6, 3.8, 0.25);
    p.body.yaw = -0.14 + 0.04 * (t * 0.9).sin();
    p.body.pitch = 0.05;
    p.breathe(t, 1.9, 0.012);
    p.body.sq -= 0.05 * strain;
    p.body.y += 0.09 * pop;
    p.body.roll = 0.1 * puzzled;
    let shake = 0.012 * beat(t, 9.0) * strain;
    let apart = mix(0.36, 0.17, push) + 0.14 * pop;
    let sway = beat(t, 0.4) + 1.5 * pop;
    for (c, kind) in [(0, PropKind::Socket { sway }), (1, PropKind::Plug { sway })] {
        let s = side(c);
        let at = vec3(s * apart + shake, 0.02 + 0.05 * pop, 1.12);
        p.props.push(Prop::new(kind, Hold::Body, at).sized(1.35));
        p.grab(
            c,
            at + vec3(s * 0.1, -0.03, 0.0),
            vec3(-s * 0.9, 0.1, 0.42),
            0.3,
        );
    }
    p.look(
        0.55 * puzzled * (t * 3.1).sin(),
        mix(0.55, -0.3, puzzled),
        1.0 + 0.15 * strain + 0.15 * pop,
    );
    p.blink(t, 2.9);
    p.mouth = mix(0.35, 0.12, puzzled) + 0.4 * strain;
    p.fx = signal(ph, 1.9, 2.05);
}

pub fn antenna(t: f32, p: &mut Pose) {
    const RATE: f32 = TAU / 8.0;
    let ph = t.rem_euclid(TRY);
    let speed = (t * RATE).cos();
    let reach = 0.5 + 0.5 * (t * 2.0 * RATE).sin();
    p.body.x = 0.3 * (t * RATE).sin();
    p.body.yaw = 0.3 * speed;
    p.body.roll = -0.06 * speed;
    p.body.y = 0.02 * (t * 7.0).sin().abs() * speed.abs() + 0.04 * reach;
    p.sidestep(t, speed, 1.9);
    let tilt = 0.28 * beat(t, 0.45);
    p.claw[1] = Claw {
        w: vec3(0.98, 0.42 + 0.16 * reach, 0.42),
        d: nrm(vec3(0.1 + tilt, 1.0, 0.2)),
        open: 0.14,
        roll: 0.0,
    };
    let lit = if beat(t, 1.2) > 0.0 { 1.0 } else { 0.0 };
    p.props.push(Prop::new(
        PropKind::Antenna { lit },
        Hold::Grip(1),
        vec3(0.0, 0.0, 0.0),
    ));
    p.claw[0] = Claw {
        w: vec3(-1.0, 0.46, 0.55),
        d: nrm(vec3(0.75, 0.45, 0.35)),
        open: 0.12,
        roll: 0.0,
    };
    p.look(0.75 + 0.2 * (t * 1.3).sin(), -0.75 + 0.15 * reach, 0.92);
    p.blink(t, 3.0);
    p.mouth = 0.22;
    p.fx = signal(ph, 2.0, 2.4);
}

pub fn router(t: f32, p: &mut Pose) {
    const HITS: [f32; 3] = [0.95, 1.45, 1.95];
    let ph = t.rem_euclid(TRY);
    let hope = window(ph, 2.1, 2.85, 0.1);
    let glum = window(ph, 2.95, 3.9, 0.25);
    let hit = HITS
        .iter()
        .map(|at| bump(ph, at - 0.03, at + 0.22))
        .fold(0.0, f32::max);
    let near = HITS
        .iter()
        .map(|at| bump(ph, at - 0.2, at + 0.2))
        .fold(0.0, f32::max);
    let raise = window(ph, 0.5, 2.25, 0.25) * (1.0 - near);
    p.body.z = -0.5;
    p.body.yaw = -0.2;
    p.body.pitch = 0.07 + 0.05 * hit;
    p.breathe(t, 1.8, 0.012);
    p.body.y += 0.06 * hope - 0.03 * glum;
    p.body.sq += 0.03 * hope - 0.05 * glum;
    p.body.roll = 0.07 * glum;

    let desk = vec3(0.0, 0.03 * hit, 1.05);
    let blink = if beat(t, 1.6) > 0.0 { 1.0 } else { 0.0 };
    p.props.push(
        Prop::new(PropKind::Router { up: hope, blink }, Hold::Ground, desk).turned(
            0.0,
            0.0,
            0.04 * hit,
        ),
    );
    let top = p
        .body
        .ground()
        .transform_point3(desk + vec3(0.22, 0.3, 0.0));
    p.grab_world(
        1,
        top + vec3(0.12, 0.55, -0.1) * raise.max(0.25 * glum),
        vec3(-0.2, -0.45, 0.75).lerp(vec3(-0.1, 0.7, 0.5), raise),
        0.08,
    );
    p.claw[0].w = vec3(-1.05, 0.2, 0.5);
    p.claw[0].d = nrm(vec3(0.3, 0.85, 0.45));
    p.look(0.12, mix(0.62, 0.35, hope), 1.0 + 0.2 * hope - 0.25 * glum);
    p.blink(t, 2.7);
    p.mouth = 0.3 + 0.6 * hope - 0.2 * glum;
    p.fx = signal(ph, 2.15, 2.9);
}

pub fn tin_can(t: f32, p: &mut Pose) {
    let peek = window(t, 3.1, 5.6, 0.5);
    let shake = window(t, 4.3, 5.1, 0.1) * beat(t, 4.0);
    let talk = window(t, 0.9, 2.1, 0.15) + window(t, 6.4, 7.4, 0.15);
    p.body.yaw = mix(-0.3, -0.12, peek) + 0.03 * (t * 0.8).sin();
    p.body.roll = mix(-0.1, 0.04, peek);
    p.breathe(t, 1.8, 0.012);
    let ear = vec3(0.98, 0.3, 0.5);
    let front = vec3(0.16 + 0.03 * shake, -0.02, 1.15);
    let at = ear.lerp(front, peek);
    p.props.push(
        Prop::new(
            PropKind::TinCan {
                sway: beat(t, 0.35) + 2.0 * shake,
            },
            Hold::Body,
            at,
        )
        .turned(0.0, mix(0.0, -0.42 * PI, peek), 0.35 * peek)
        .sized(1.25),
    );
    p.grab(
        1,
        at + vec3(0.08, -0.12, 0.0).lerp(vec3(0.17, -0.02, 0.0), peek),
        vec3(-0.15, 0.95, 0.2).lerp(vec3(-0.85, 0.2, 0.4), peek),
        0.3,
    );
    p.claw[0].w = vec3(-1.08, 0.22 + 0.12 * talk, 0.45);
    p.claw[0].d = nrm(vec3(0.1, 0.9, 0.4));
    p.claw[0].open = 0.35 + 0.35 * talk;
    p.look(
        mix(-0.35 + 0.25 * (t * 1.1).sin(), 0.1, peek),
        mix(-0.35, 0.65, peek),
        1.0 + 0.1 * peek,
    );
    p.blink(t, 2.8);
    p.mouth = 0.15 + 0.6 * talk * beat(t, 2.6).abs();
    p.fx = signal(t.rem_euclid(TRY), 2.0, 2.4);
}
