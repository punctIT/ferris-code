use glam::vec3;

use crate::mascot::animation::pose::{Claw, Fx, Hold, Pose, Prop, PropKind, beat, side};
use crate::mascot::motion::math::{TAU, back_out, bump, mix, nrm, sstep, window};

pub fn placard(t: f32, p: &mut Pose) {
    const LOOP: f32 = 6.0;
    const SHOWN: f32 = 1.35;
    let ph = t.rem_euclid(LOOP);
    let lift = back_out((ph - 0.15) / 0.5) * (1.0 - sstep(LOOP - 0.35, LOOP, ph));
    let twirl = sstep(0.3, SHOWN, ph) + sstep(3.3, 4.1, ph);
    let spinning = window(ph, 0.3, SHOWN, 0.2) + window(ph, 3.3, 4.1, 0.2);
    let proud = window(ph, SHOWN, 3.4, 0.25) + window(ph, 4.0, LOOP - 0.3, 0.25);
    let sway = beat(ph, 0.75);
    p.hop((ph - SHOWN + 0.2) / 0.65, 0.2);
    p.hop((ph - 3.95) / 0.6, 0.16);
    p.body.yaw = -0.1 + 0.06 * sway * proud;
    p.body.roll = 0.07 * sway * proud;
    p.body.y += 0.03 * beat(ph, 1.5).abs() * proud;
    p.body.pitch = -0.05 * lift;

    let at = vec3(0.0, mix(-0.1, 0.98, lift), mix(1.0, 0.42, lift));
    p.props
        .push(Prop::new(PropKind::Placard, Hold::Body, at).turned(
            0.0,
            TAU * twirl,
            0.05 * beat(ph, 3.0) * spinning,
        ));
    for c in 0..2 {
        let s = side(c);
        let roll = 0.05 * (t * TAU * 2.6 + c as f32 * 3.1).sin() * spinning;
        p.grab(
            c,
            at + vec3(s * 0.05, -0.16 + 0.14 * s + roll, 0.02),
            vec3(-s * 0.8, 0.5, 0.25),
            0.18,
        );
    }
    p.look(0.0, mix(0.1, -0.55, spinning), mix(1.05, 0.45, proud));
    p.blink(t, 2.7);
    p.mouth = 0.55 + 0.4 * proud;
    let age = if ph < 3.0 { ph - SHOWN } else { ph - 4.1 };
    p.fx = Fx::Burst { age };
}

pub fn flag(t: f32, p: &mut Pose) {
    let swing = beat(t, 0.55);
    let turn = (t * TAU * 0.55).cos();
    let step = beat(t, 1.1).abs();
    p.body.x = 0.1 * beat(t, 0.275);
    p.sidestep(t, 0.9 * (t * TAU * 0.275).cos(), 1.6);
    p.body.y = 0.055 * step;
    p.body.sq = 1.0 + 0.03 * step;
    p.body.yaw = -0.08 - 0.1 * swing;
    p.body.roll = 0.09 * swing;
    p.claw[1] = Claw {
        w: vec3(1.04 + 0.06 * swing, 0.44 + 0.05 * step, 0.46),
        d: nrm(vec3(0.05 + 0.3 * swing, 1.0, 0.24)),
        open: 0.12,
        roll: 0.0,
    };
    p.props.push(
        Prop::new(
            PropKind::Flag {
                wave: t * TAU * 1.1,
                lag: turn,
            },
            Hold::Grip(1),
            vec3(0.0, 0.0, 0.0),
        )
        .turned(0.1, 0.12 * turn, 0.02 - 0.34 * swing),
    );
    let cheer = beat(t, 1.1);
    p.claw[0] = Claw {
        w: vec3(-1.06, 0.42 + 0.12 * cheer, 0.42),
        d: nrm(vec3(-0.12, 1.0, 0.25)),
        open: 0.35 + 0.3 * cheer.max(0.0),
        roll: 0.0,
    };
    p.look(
        0.3 + 0.2 * swing,
        -0.35,
        mix(1.05, 0.5, window(t.rem_euclid(3.0), 1.9, 2.8, 0.2)),
    );
    p.blink(t, 3.1);
    p.mouth = 0.75 + 0.2 * swing;
}

pub fn horn(t: f32, p: &mut Pose) {
    const EVERY: f32 = 1.7;
    const TOOT: f32 = 0.55;
    let ph = t.rem_euclid(EVERY);
    let breath = window(ph, 0.05, TOOT, 0.2);
    let out = sstep(TOOT - 0.05, TOOT + 0.12, ph) * (1.0 - sstep(1.12, 1.42, ph));
    let tremble = out * (ph * 46.0).sin();
    p.hop((ph - TOOT + 0.12) / 0.62, 0.24);
    p.body.yaw = 0.34;
    p.body.pitch = -0.12 * breath + 0.06 * out;
    p.body.roll = -0.05 * out;
    p.body.sq += 0.06 * breath;
    p.body.y += 0.02 * breath;

    let lips = vec3(0.06, 0.1, 0.86);
    p.props.push(
        Prop::new(PropKind::Horn { out, tremble }, Hold::Body, lips).turned(0.0, -0.72, 0.14),
    );
    p.props.push(
        Prop::new(PropKind::PartyHat, Hold::Body, vec3(0.03, 0.6, -0.02)).turned(
            -0.06,
            0.0,
            -0.14 + 0.05 * out,
        ),
    );
    p.grab(
        1,
        lips + vec3(0.16, -0.05, 0.1),
        vec3(-0.75, 0.55, 0.2),
        0.12,
    );
    p.claw[0] = Claw {
        w: vec3(-1.06, mix(0.26, 0.58, out), 0.42),
        d: nrm(vec3(mix(0.15, -0.2, out), 1.0, 0.25)),
        open: mix(0.2, 0.75, out),
        roll: 0.0,
    };
    p.look(
        0.35,
        mix(-0.1, -0.3, breath),
        1.0 + 0.18 * breath - 0.6 * out,
    );
    p.mouth = 0.12 + 0.1 * breath;
    p.fx = Fx::Toot {
        age: ph - TOOT - 0.08,
        id: (t / EVERY).floor(),
    };
}

pub fn surprise(t: f32, p: &mut Pose) {
    const LOOP: f32 = 4.0;
    const POP: f32 = 1.25;
    const TAPS: [f32; 2] = [0.4, 0.75];
    let ph = t.rem_euclid(LOOP);
    let near = |by: f32| {
        TAPS.iter()
            .map(|at| bump(ph, at - by, at + by))
            .fold(0.0, f32::max)
    };
    let tap = near(0.12);
    let back = sstep(LOOP - 0.6, LOOP - 0.1, ph);
    let since = (ph - POP).max(0.0);
    let bounce = (-2.4 * since).exp() * (since * 13.0).sin();
    let up = sstep(POP, POP + 0.12, ph) * (1.0 - back);
    let lid = sstep(POP - 0.04, POP + 0.12, ph) * (1.0 - back);
    let joy = sstep(POP + 0.1, POP + 0.35, ph) * (1.0 - sstep(LOOP - 0.75, LOOP - 0.45, ph));
    let hush = window(ph, 0.95, POP + 0.05, 0.1);

    p.body.x = -0.42;
    p.body.z = -0.3;
    p.body.yaw = mix(0.2, 0.04, joy);
    p.body.pitch = 0.05 + 0.05 * hush - 0.08 * joy;
    p.breathe(t, 2.0, 0.01);
    p.hop((ph - POP) / 0.6, 0.3);
    p.body.y += 0.05 * beat(ph, 1.5).abs() * joy - 0.04 * hush;
    p.body.sq -= 0.05 * hush;
    p.body.roll = 0.06 * beat(ph, 1.5) * joy;

    let shake = 0.05 * hush * (ph * 60.0).sin();
    let stand = vec3(1.08, 0.0, 0.5);
    p.props.push(
        Prop::new(
            PropKind::Surprise {
                lid,
                up: up * (1.0 + 0.32 * bounce),
                lean: 0.35 * bounce,
            },
            Hold::World,
            stand,
        )
        .turned(0.0, -0.22, shake - 0.03 * tap),
    );

    let top = stand + vec3(-0.04, 0.46, 0.04);
    let knock = top + vec3(-0.03, 0.26 * (1.0 - tap), -0.02);
    p.grab_world(1, knock, vec3(0.35, -0.5, 0.7), 0.08);
    let ready = p.claw[1];
    p.claw[1] = Claw {
        w: ready.w.lerp(vec3(0.98, 0.58, 0.36), joy),
        d: nrm(ready.d.lerp(vec3(-0.1, 1.0, 0.2), joy)),
        open: mix(0.1, 0.35 + 0.3 * beat(ph, 3.0).max(0.0), joy),
        roll: 0.0,
    };
    p.claw[0] = Claw {
        w: vec3(-1.05, 0.2, 0.5).lerp(vec3(-1.08, 0.56, 0.38), joy),
        d: nrm(vec3(0.3, 0.85, 0.4).lerp(vec3(-0.12, 1.0, 0.2), joy)),
        open: mix(0.2, 0.35 + 0.3 * beat(ph + 0.17, 3.0).max(0.0), joy),
        roll: 0.0,
    };
    p.look(
        mix(0.7, 0.45, joy),
        mix(0.35, -0.45, joy),
        1.0 + 0.2 * hush - 0.5 * joy,
    );
    p.blink(t, 3.4);
    p.mouth = mix(0.3, 1.0, joy) - 0.15 * hush;
    p.fx = Fx::Burst { age: ph - POP };
}
