use glam::{Quat, Vec3, vec3};

use crate::mascot::model::props::kit::Kit;
use crate::mascot::model::shapes::material::{self as mat, Material};
use crate::mascot::motion::math::{TAU, mix};

const TICK: [Vec3; 3] = [
    Vec3::new(-0.4, 0.02, 0.0),
    Vec3::new(-0.12, -0.27, 0.0),
    Vec3::new(0.42, 0.33, 0.0),
];

fn tick(k: &mut Kit<'_>, c: Vec3, size: f32, turn: Quat, mat: Material) {
    let points = TICK.map(|p| c + turn * (p * size));
    let r = 0.105 * size;
    k.rod(points[0], points[1], r, r, mat);
    k.rod(points[1], points[2], r, r, mat);
}

pub(super) fn placard(k: &mut Kit<'_>) {
    const C: Vec3 = Vec3::new(0.0, 0.62, 0.0);
    k.rod(
        vec3(0.0, -0.36, 0.0),
        vec3(0.0, 0.5, 0.0),
        0.036,
        0.036,
        mat::STICK,
    );
    k.block(C, vec3(0.43, 0.36, 0.034), 0.034, mat::LEAF);
    k.block(C, vec3(0.375, 0.305, 0.046), 0.02, mat::PAPER);
    for face in [1.0, -1.0] {
        let turn = Quat::from_rotation_y(if face > 0.0 { 0.0 } else { TAU / 2.0 });
        tick(k, C + Vec3::Z * (0.05 * face), 0.62, turn, mat::LEAF);
    }
}

pub(super) fn flag(k: &mut Kit<'_>, wave: f32, lag: f32) {
    const COLUMNS: usize = 7;
    const STEP: f32 = 0.125;
    const HALF: f32 = 0.27;
    const TOP: f32 = 0.98;
    let pole = vec3(0.0, TOP + 0.05, 0.0);
    k.rod(vec3(0.0, -0.3, 0.0), pole, 0.034, 0.03, mat::STICK);
    k.ball(pole + Vec3::Y * 0.04, Vec3::splat(0.062), mat::GOLD);

    let point = |x: f32| {
        let far = x / (COLUMNS as f32 * STEP);
        let ripple = (wave - far * 4.6).sin() * far;
        let droop = -0.07 * far * far;
        vec3(
            -x,
            droop + 0.035 * ripple,
            0.12 * ripple + 0.1 * lag * far * far,
        )
    };
    let hem = TOP - HALF;
    for i in 0..COLUMNS {
        let (a, b) = (point(i as f32 * STEP), point((i + 1) as f32 * STEP));
        let along = b - a;
        let turn = Quat::from_rotation_arc(-Vec3::X, along.normalize());
        let half = vec3(along.length() / 2.0 + 0.012, HALF, 0.016);
        let c = (a + b) / 2.0 + Vec3::Y * hem;
        k.slab(c, half, 0.014, turn, mat::LEAF);
    }
    let on_cloth = |p: Vec3| {
        let x = COLUMNS as f32 * STEP * 0.5 - p.x * 0.72;
        point(x) + vec3(0.0, hem + p.y * 0.72, 0.03)
    };
    let mut drawn = Vec::with_capacity(5);
    for pair in TICK.windows(2) {
        let steps = if drawn.is_empty() { 1 } else { 2 };
        for i in 0..steps {
            drawn.push(on_cloth(pair[0].lerp(pair[1], i as f32 / steps as f32)));
        }
    }
    drawn.push(on_cloth(TICK[2]));
    for pair in drawn.windows(2) {
        k.rod(pair[0], pair[1], 0.052, 0.052, mat::PAPER);
    }
}

pub(super) fn party_hat(k: &mut Kit<'_>) {
    k.rod(
        vec3(0.0, 0.1, 0.0),
        vec3(0.0, 0.56, 0.0),
        0.27,
        0.035,
        mat::CONE,
    );
    k.drum(vec3(0.0, 0.04, 0.0), Vec3::Y, 0.29, 0.05, mat::HONEY);
    k.ball(vec3(0.0, 0.62, 0.0), Vec3::splat(0.085), mat::WOOL);
}

const PIPE: f32 = 0.2;

fn paper(out: f32) -> f32 {
    mix(0.06, 0.78, out)
}

pub(super) fn horn_tip(out: f32) -> Vec3 {
    vec3(PIPE + paper(out), 0.06, 0.0)
}

pub(super) fn horn(k: &mut Kit<'_>, out: f32, tremble: f32) {
    const BANDS: usize = 6;
    k.rod(Vec3::ZERO, vec3(PIPE, 0.0, 0.0), 0.034, 0.062, mat::HONEY);
    k.drum(vec3(PIPE, 0.0, 0.0), Vec3::X, 0.085, 0.045, mat::GOLD);
    let at = |i: usize| {
        let far = i as f32 / BANDS as f32;
        let lift = 0.05 * far * far + 0.022 * tremble * far;
        vec3(PIPE + paper(out) * far, lift, 0.0)
    };
    for i in 0..BANDS {
        let color = if i % 2 == 0 { mat::SKY } else { mat::PAPER };
        k.strip(at(i), at(i + 1), [0.068, 0.068], Vec3::Z, 0.75, 0.0, color);
    }
    let roll = mix(0.17, 0.075, out);
    let c = at(BANDS) - vec3(0.0, roll * 0.75, 0.0);
    k.drum(c, Vec3::Z, roll, 0.13, mat::SKY);
    k.drum(c, Vec3::Z, roll * 0.68, 0.15, mat::PAPER);
    k.drum(c, Vec3::Z, roll * 0.36, 0.17, mat::SKY);
}

pub(super) fn surprise(k: &mut Kit<'_>, lid: f32, up: f32, lean: f32) {
    const HALF: f32 = 0.27;
    const TOP: f32 = 0.42;
    const COILS: usize = 12;
    const TURNS: f32 = 3.0;
    k.block(
        vec3(0.0, TOP / 2.0, 0.0),
        vec3(HALF, TOP / 2.0, HALF),
        0.03,
        mat::SKY,
    );
    k.block(
        vec3(0.0, TOP / 2.0, 0.0),
        vec3(0.065, TOP / 2.0 - 0.005, HALF + 0.012),
        0.01,
        mat::HONEY,
    );

    let hinge = vec3(0.0, TOP, -HALF);
    let open = Quat::from_rotation_x(-2.6 * lid);
    let over = |v: Vec3| hinge + open * (v - hinge);
    k.slab(
        over(vec3(0.0, TOP + 0.03, 0.0)),
        vec3(HALF + 0.035, 0.04, HALF + 0.035),
        0.025,
        open,
        mat::SKY,
    );
    k.slab(
        over(vec3(0.0, TOP + 0.034, 0.0)),
        vec3(0.065, 0.045, HALF + 0.045),
        0.02,
        open,
        mat::HONEY,
    );
    k.shadow(Vec3::ZERO, 0.4, 0.8);
    if up < 0.02 {
        return;
    }

    let height = 0.5 * up;
    let spine = |f: f32| vec3(lean * f * f * 0.5, TOP + height * f, 0.0);
    let coil = |i: usize| {
        let f = i as f32 / COILS as f32;
        let (s, c) = (TAU * TURNS * f).sin_cos();
        spine(f) + vec3(c, 0.0, s) * 0.085
    };
    for i in 0..COILS {
        k.rod(coil(i), coil(i + 1), 0.021, 0.021, mat::STEEL);
    }
    let turn = Quat::from_rotation_z(-0.6 * lean);
    let c = spine(1.0) + turn * vec3(0.0, 0.24 * up.min(1.0), 0.0);
    k.drum(c, turn * Vec3::Z, 0.25, 0.09, mat::LEAF);
    k.drum(c, turn * Vec3::Z, 0.21, 0.1, mat::PAPER);
    tick(k, c + Vec3::Z * 0.055, 0.34, turn, mat::LEAF);
}
