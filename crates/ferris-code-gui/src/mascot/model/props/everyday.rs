use glam::{Quat, Vec3, vec3};

use crate::mascot::model::props::kit::Kit;
use crate::mascot::model::shapes::material::{self as mat, Material};
use crate::mascot::motion::math::{PI, nrm};

pub(super) fn laptop(k: &mut Kit<'_>) {
    const HINGE: f32 = 0.27;
    const LID: f32 = 0.27;
    k.block(
        vec3(0.0, 0.03, 0.0),
        vec3(0.56, 0.028, 0.29),
        0.02,
        mat::ALUMINIUM,
    );
    k.block(
        vec3(0.0, 0.06, 0.03),
        vec3(0.47, 0.006, 0.14),
        0.004,
        mat::RUBBER,
    );
    let tilt = Quat::from_rotation_x(0.32);
    let up = tilt * Vec3::Y;
    k.slab(
        vec3(0.0, 0.05, HINGE) + up * LID,
        vec3(0.56, LID, 0.02),
        0.018,
        tilt,
        mat::LID,
    );
    k.shadow(vec3(0.0, 0.0, 0.0), 0.62, 0.75);
}

pub(super) fn gamepad(k: &mut Kit<'_>, left: f32, right: f32) {
    let body = mat::PLASTIC;
    k.block(Vec3::ZERO, vec3(0.3, 0.05, 0.14), 0.05, body);
    for s in [-1.0, 1.0] {
        k.ball(vec3(s * 0.29, 0.0, 0.02), vec3(0.15, 0.065, 0.15), body);
        k.rod(
            vec3(s * 0.31, -0.01, 0.08),
            vec3(s * 0.37, -0.03, 0.24),
            0.075,
            0.055,
            body,
        );
    }
    let pad = vec3(-0.29, 0.066 - 0.014 * left, 0.0);
    k.block(pad, vec3(0.075, 0.014, 0.026), 0.008, mat::GRAPHITE);
    k.block(pad, vec3(0.026, 0.014, 0.075), 0.008, mat::GRAPHITE);
    let buttons = [
        (vec3(0.0, 0.0, -0.06), mat::HONEY),
        (vec3(0.06, 0.0, 0.0), mat::ROSE),
        (vec3(0.0, 0.0, 0.06), mat::MINT),
        (vec3(-0.06, 0.0, 0.0), mat::SKY),
    ];
    for (i, (at, color)) in buttons.into_iter().enumerate() {
        let press = if i == 1 { right } else { 0.0 };
        k.ball(
            vec3(0.29, 0.062 - 0.02 * press, 0.0) + at,
            Vec3::new(0.03, 0.022, 0.03),
            color,
        );
    }
    for (s, lean) in [(-1.0, left), (1.0, right)] {
        let base = vec3(s * 0.11, 0.05, 0.07);
        let top = base + vec3(0.03 * lean, 0.045, -0.02 * lean);
        k.ball(top, vec3(0.048, 0.02, 0.048), mat::GRAPHITE);
    }
}

pub(super) fn mug(k: &mut Kit<'_>) {
    k.drum(vec3(0.0, 0.02, 0.0), Vec3::Y, 0.15, 0.3, mat::PLASTIC);
    k.drum(vec3(0.0, 0.0, 0.0), Vec3::Y, 0.153, 0.07, mat::SKY);
    k.drum(vec3(0.0, 0.168, 0.0), Vec3::Y, 0.125, 0.012, mat::COFFEE);
    k.arch(
        vec3(0.14, 0.02, 0.0),
        Quat::from_rotation_z(-PI / 2.0),
        vec3(0.09, 0.1, 0.22),
        mat::PLASTIC,
    );
}

pub(super) fn headphones(k: &mut Kit<'_>) {
    k.arch(
        vec3(0.0, 0.26, -0.06),
        Quat::IDENTITY,
        vec3(1.04, 0.62, 1.5),
        mat::PLASTIC,
    );
    for s in [-1.0, 1.0] {
        let c = vec3(s * 1.03, 0.2, 0.1);
        let axis = vec3(s, 0.0, 0.55);
        let out = nrm(axis);
        k.drum(c, axis, 0.27, 0.2, mat::PLASTIC);
        k.drum(c + out * 0.11, axis, 0.19, 0.06, mat::MINT);
        k.drum(c - out * 0.12, axis, 0.23, 0.08, mat::RUBBER);
    }
}

pub(super) fn book(k: &mut Kit<'_>, flip: f32) {
    const HALF: Vec3 = Vec3::new(0.24, 0.29, 0.018);
    const OPEN: f32 = 0.32;
    for s in [-1.0, 1.0] {
        let turn = Quat::from_rotation_y(s * OPEN);
        let out = turn * (Vec3::X * s);
        let back = turn * -Vec3::Z;
        k.slab(out * HALF.x, HALF, 0.012, turn, mat::COVER);
        k.slab(
            out * (HALF.x - 0.012) + back * 0.045,
            vec3(HALF.x - 0.025, HALF.y - 0.02, 0.03),
            0.008,
            turn,
            mat::PAPER,
        );
    }
    if flip > 0.0 && flip < 1.0 {
        let a = OPEN + 0.25 + flip * (PI - 2.0 * OPEN - 0.5);
        let out = vec3(a.cos(), 0.0, -a.sin());
        k.slab(
            out * 0.22 - Vec3::Z * 0.06 + Vec3::Y * 0.02,
            vec3(0.21, 0.28, 0.005),
            0.004,
            Quat::from_rotation_y(a),
            mat::PAPER,
        );
    }
}

pub(super) fn bulb(k: &mut Kit<'_>, lit: f32) {
    let glass = Material {
        shade: mat::rgb(0xF0A828),
        ..mat::HONEY.glowing(0.85 * lit)
    };
    let glass = if lit > 0.05 { glass } else { mat::PLASTIC };
    k.ball(vec3(0.0, 0.08, 0.0), Vec3::splat(0.24), glass);
    k.rod(
        vec3(0.0, -0.06, 0.0),
        vec3(0.0, -0.17, 0.0),
        0.16,
        0.1,
        glass,
    );
    for i in 0..3 {
        let y = -0.25 - 0.05 * i as f32;
        k.drum(
            vec3(0.0, y, 0.0),
            Vec3::Y,
            0.1 - 0.012 * i as f32,
            0.04,
            mat::STEEL,
        );
    }
}
