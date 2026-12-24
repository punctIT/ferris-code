use glam::{Vec3, vec3};

use crate::mascot::animation::pose::{
    Fx, Gait, GaitDir, Hold, Impact, Lamp, Pose, Prop, PropKind, beat, side,
};
use crate::mascot::model::props::CRATE_HALF;
use crate::mascot::motion::math::{
    PI, TAU, back_out, bump, clamp, frac, hash1, mix, nrm, sstep, wander, window,
};

pub fn hammer(t: f32, p: &mut Pose) {
    let vx = (t * 1.1).cos();
    p.body.x = 0.18 * (t * 1.1).sin();
    p.body.yaw = -0.2 + 0.05 * (t * 0.7).sin();
    p.gait = Some(Gait {
        phase: t * 2.8,
        amp: 0.07 * vx.abs(),
        dir: GaitDir::Side,
        sign: if vx >= 0.0 { 1.0 } else { -1.0 },
        lift: 0.07,
    });
    let mut impacts = Vec::new();
    let mut dip: f32 = 0.0;
    for (c, claw) in p.claw.iter_mut().enumerate() {
        let s = side(c);
        let u = t * 1.7 + c as f32 * 0.5;
        let ph = frac(u);
        let k = if ph < 0.6 {
            sstep(0.0, 0.6, ph)
        } else if ph < 0.72 {
            let q = (ph - 0.6) / 0.12;
            1.0 - q * q
        } else {
            0.0
        };
        claw.w = vec3(s * 0.75, 0.0, 0.75).lerp(vec3(s * 0.95, 0.5, 0.5), k);
        claw.d = nrm(vec3(-s * 0.1, -0.7, 0.7).lerp(vec3(-s * 0.1, 0.7, 0.7), k));
        claw.open = 0.1 + 0.5 * k;
        let age = frac(u - 0.72) / 1.7;
        if age < 0.42 && u > 0.72 {
            impacts.push(Impact {
                id: (u - 0.72).floor() * 2.0 + c as f32,
                age,
                at: vec3(s * 0.69, -0.42, 1.17),
            });
        }
        dip = dip.max(bump(ph, 0.72, 0.85));
    }
    p.body.y = -0.03 * dip + 0.01 * (t * 5.6).sin();
    p.body.sq = 1.0 - 0.04 * dip;
    p.body.pitch = 0.08 + 0.04 * dip;
    for (e, eye) in p.eye.iter_mut().enumerate() {
        eye.pitch = 0.7 + 0.1 * wander(t, e as f32);
        eye.yaw = 0.35 * (t * 1.7 * PI).sin();
    }
    p.mouth = 0.25 + 0.25 * (t * 11.0).sin();
    p.fx = Fx::Sparks(impacts);
}

pub fn code(t: f32, p: &mut Pose) {
    let cyc = t.rem_euclid(6.0);
    let pause = window(cyc, 3.9, 5.05, 0.2);
    let enter = bump(cyc, 5.0, 5.5);
    let typing = (1.0 - pause) * (1.0 - window(cyc, 4.9, 5.8, 0.1));
    p.body.z = -0.55;
    p.body.yaw = -0.27 + 0.03 * (t * 0.8).sin();
    p.body.pitch = 0.08 - 0.08 * pause;
    p.body.roll = 0.07 * pause;
    p.body.y = 0.01 * (t * 13.0).sin() * typing + 0.05 * enter;
    p.body.sq = 1.0 + 0.03 * enter - 0.05 * bump(cyc, 5.45, 5.7);

    let desk = vec3(0.0, 0.0, 1.06);
    p.props
        .push(Prop::new(PropKind::Laptop, Hold::Ground, desk));
    for c in 0..2 {
        let s = side(c);
        let key = (t * 7.0 + 0.5 * c as f32).floor();
        let press = bump(frac(t * 7.0 + 0.5 * c as f32), 0.0, 0.7) * typing;
        let reach = 0.1 * (hash1(key + 9.0 * c as f32) - 0.5) * typing;
        let slam = if c == 1 { 0.42 * enter } else { 0.0 };
        let chin = if c == 1 { pause } else { 0.0 };
        let keys = vec3(s * 0.5 + reach, -0.14 + 0.09 * press + slam, 1.0);
        let at = keys.lerp(vec3(0.3, 0.0, 0.92), chin);
        let d = vec3(-s * 0.35, -0.5, 0.75).lerp(vec3(-0.7, 0.5, 0.1), chin);
        p.grab(c, at, d, 0.18 + 0.2 * press);
    }

    let scan = frac(t * 0.9) * 1.4 - 0.7;
    p.look(
        scan * (1.0 - pause) + 0.4 * pause,
        mix(0.6, -0.45, pause),
        mix(1.0, 1.08, enter),
    );
    p.blink(t + 1.0, 3.3);
    p.mouth = mix(0.28, 0.12, pause) + 0.7 * window(cyc, 5.3, 6.0, 0.15);
    p.lamp = Lamp {
        at: vec3(0.0, 0.12, 1.25),
        color: vec3(0.35, 0.65, 1.0),
        power: 0.5 + 0.05 * (t * 9.0).sin() + 0.25 * enter,
    };
    p.fx = Fx::Code;
}

fn crate_spot(level: usize) -> Vec3 {
    let shift = [0.0, -0.035, 0.025][level % 3];
    vec3(1.2 + shift, CRATE_HALF * (2.0 * level as f32 + 1.0), 0.3)
}

pub fn crates(t: f32, p: &mut Pose) {
    const EACH: f32 = 1.4;
    const LOOP: f32 = 6.0;
    let cyc = t.rem_euclid(LOOP);
    let level = (cyc / EACH) as usize;
    let u = frac(cyc / EACH);
    let busy = level < 3;
    let ship = sstep(LOOP - 0.55, LOOP - 0.1, cyc);
    let cheer = window(cyc, 3.0 * EACH, LOOP - 0.3, 0.2);

    p.body.x = -0.34;
    p.body.z = -0.1;
    p.body.yaw = if busy {
        mix(-0.42, 0.4, sstep(0.3, 0.6, u) * (1.0 - sstep(0.88, 1.0, u)))
    } else {
        mix(-0.42, 0.15, cheer)
    };
    p.breathe(t, 2.2, 0.01);
    let throw = if busy { bump(u, 0.24, 0.5) } else { 0.0 };
    let load = if busy { bump(u, 0.04, 0.3) } else { 0.0 };
    p.body.sq += 0.05 * throw - 0.05 * load;
    p.body.y += 0.08 * throw - 0.03 * load;

    let rest_dir = [p.claw[0].d, p.claw[1].d];
    let source = vec3(-1.42, 0.24, 0.42);
    let raised = vec3(-1.32, 1.02, 0.3);
    let mut hand = raised;
    for i in 0..3 {
        let started = (cyc - i as f32 * EACH) / EACH;
        if started < 0.0 {
            continue;
        }
        let k = started.min(1.0);
        let spot = crate_spot(i);
        let (at, spin, size) = if k < 0.36 {
            let lift = sstep(0.06, 0.36, k);
            hand = source.lerp(raised, lift);
            (hand + vec3(0.0, 0.2, 0.0), 0.0, back_out(k / 0.12))
        } else if k < 0.78 {
            let q = (k - 0.36) / 0.42;
            let from = raised + vec3(0.0, 0.2, 0.0);
            let arc = vec3(0.0, 4.0 * 0.62 * q * (1.0 - q), 0.0);
            hand = raised;
            (from.lerp(spot, q) + arc, -PI * q, 1.0)
        } else {
            hand = raised.lerp(source, sstep(0.82, 1.0, k));
            let settle = 1.0 - 0.08 * bump(k, 0.78, 0.9);
            (spot, -PI, settle)
        };
        p.props.push(
            Prop::new(PropKind::Crate, Hold::World, at)
                .turned(0.0, 0.16 * (i as f32 - 1.0), spin)
                .sized(size.max(0.0) * (1.0 - ship)),
        );
    }
    p.props.retain(|c| c.size > 0.02);

    let rest = p.claw[1];
    p.grab_world(0, hand, vec3(-0.25, 0.9, 0.35), 0.62);
    if busy {
        let pat = window(u, 0.55, 1.0, 0.14);
        let guide = crate_spot(level) + vec3(-0.2, 0.3, 0.12);
        p.grab_world(1, guide, vec3(0.6, 0.45, 0.4), 0.5);
        p.claw[1].w = rest.w.lerp(p.claw[1].w, pat);
        p.claw[1].d = nrm(rest.d.lerp(p.claw[1].d, pat));
    }
    let free = window(cyc, 3.0 * EACH, LOOP, 0.35);
    for (c, aside) in rest_dir.into_iter().enumerate() {
        let raised = vec3(
            side(c) * 1.08,
            0.5 + 0.06 * beat(t + 0.2 * c as f32, 2.0),
            0.4,
        );
        p.claw[c].w = p.claw[c].w.lerp(raised, free);
        p.claw[c].d = nrm(p.claw[c].d.lerp(aside, free));
        p.claw[c].open = mix(p.claw[c].open, 0.3 + 0.4 * beat(t, 2.0).max(0.0), free);
    }
    let watch = if busy {
        mix(-0.8, 0.9, sstep(0.36, 0.75, u) * (1.0 - sstep(0.9, 1.0, u)))
    } else {
        mix(-0.8, 0.7, free)
    };
    p.look(
        watch,
        if busy {
            -0.55 * bump(u, 0.3, 0.85)
        } else {
            0.0
        },
        mix(1.0, 0.45, cheer),
    );
    p.mouth = mix(0.3 + 0.4 * throw, 1.0, cheer);
    p.sidestep(t, 0.35 * throw, 2.0);
    if !busy {
        p.fx = Fx::Party {
            age: cyc - 3.0 * EACH,
            id: (t / LOOP).floor(),
        };
    }
}

pub fn gears(t: f32, p: &mut Pose) {
    const STROKE: f32 = 1.3;
    const BIG: (usize, f32) = (10, 0.4);
    const SMALL: (usize, f32) = (6, 0.23);
    let u = t / STROKE;
    let ph = frac(u);
    let pull = sstep(0.1, 0.55, ph);
    let back = sstep(0.62, 1.0, ph);
    let turned = (u.floor() + pull) * TAU / BIG.0 as f32 * 2.0;
    p.body.x = -0.52;
    p.body.z = -0.3;
    p.body.yaw = 0.16 + 0.1 * (pull - back);
    p.body.roll = -0.09 * (pull - back);
    p.body.y = 0.03 * (pull - back) + 0.01 * (t * 3.0).sin();
    p.body.sq = 1.0 - 0.03 * bump(ph, 0.1, 0.55);

    let hub = vec3(0.82, 0.52, 0.5);
    let reach = BIG.1 + SMALL.1 + 0.1;
    let small = hub + vec3(0.5, 0.866, 0.0) * reach;
    let ratio = BIG.0 as f32 / SMALL.0 as f32;
    p.props.push(
        Prop::new(
            PropKind::Gear {
                teeth: BIG.0,
                radius: BIG.1,
            },
            Hold::World,
            hub,
        )
        .turned(0.0, 0.0, -turned),
    );
    p.props.push(
        Prop::new(
            PropKind::Gear {
                teeth: SMALL.0,
                radius: SMALL.1,
            },
            Hold::World,
            small,
        )
        .turned(0.0, 0.0, turned * ratio + 0.52),
    );
    let swing = 3.0 - 1.0 * (pull - back);
    let handle = vec3(swing.cos(), swing.sin(), 0.0) * 0.56;
    p.props.push(Prop::new(
        PropKind::Wrench { to: handle },
        Hold::World,
        hub + vec3(0.0, 0.0, 0.15),
    ));
    p.grab_world(
        1,
        hub + handle * 0.9 + vec3(0.0, 0.0, 0.2),
        vec3(-0.1, 0.5, 0.7),
        0.3,
    );
    p.claw[0].w = vec3(-1.12, 0.24 + 0.05 * (t * 2.0).sin(), 0.45);
    p.claw[0].d = nrm(vec3(0.1, 0.9, 0.4));
    p.claw[0].open = 0.2 + 0.3 * pull * (1.0 - back);
    p.look(
        clamp(0.75 + 0.1 * (t * 2.3).sin(), -1.0, 1.0),
        0.3 - 0.3 * pull,
        1.0 - 0.3 * bump(ph, 0.1, 0.55),
    );
    p.blink(t, 3.9);
    p.mouth = 0.2 + 0.5 * bump(ph, 0.5, 0.95);
}
