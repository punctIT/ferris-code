use glam::{Mat4, Quat, Vec3, vec3};

use crate::mascot::math::{PI, TAU, nrm};
use crate::mascot::model::material::{self as mat, Material};
use crate::mascot::model::props::CRATE_HALF;
use crate::mascot::model::props::kit::Kit;
use crate::mascot::model::rig::MeshKind;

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

pub(super) fn wooden_crate(k: &mut Kit<'_>) {
    k.block(Vec3::ZERO, Vec3::splat(CRATE_HALF), 0.02, mat::WOOD);
    k.shadow(vec3(0.0, -CRATE_HALF, 0.0), 0.28, 0.7);
}

pub(super) fn gear(k: &mut Kit<'_>, teeth: usize, radius: f32) {
    let depth = 0.16;
    let metal = if teeth > 8 { mat::STEEL } else { mat::HONEY };
    k.drum(Vec3::ZERO, Vec3::Z, radius, depth, metal);
    for i in 0..teeth {
        let a = TAU * i as f32 / teeth as f32;
        k.slab(
            vec3(a.cos(), a.sin(), 0.0) * (radius + 0.035),
            vec3(0.07, 0.055, depth / 2.0),
            0.018,
            Quat::from_rotation_z(a),
            metal,
        );
    }
    k.drum(
        Vec3::ZERO,
        Vec3::Z,
        radius * 0.62,
        depth + 0.03,
        mat::GRAPHITE,
    );
    k.drum(Vec3::ZERO, Vec3::Z, radius * 0.24, depth + 0.1, metal);
}

pub(super) fn wrench(k: &mut Kit<'_>, to: Vec3) {
    let along = nrm(to);
    k.strip(Vec3::ZERO, to, [0.045, 0.055], Vec3::Z, 0.6, 0.0, mat::ROSE);
    let turn = Quat::from_rotation_arc(Vec3::Y, -along);
    for s in [-1.0, 1.0] {
        k.strip(
            turn * vec3(s * 0.03, -0.06, 0.0),
            turn * vec3(s * 0.1, 0.12, 0.0),
            [0.05, 0.035],
            Vec3::Z,
            0.7,
            0.0,
            mat::STEEL,
        );
    }
}

pub(super) fn sign(k: &mut Kit<'_>) {
    k.rod(
        vec3(0.0, -0.18, 0.0),
        vec3(0.0, 0.5, 0.0),
        0.035,
        0.035,
        mat::STICK,
    );
    k.block(
        vec3(0.0, 0.62, 0.0),
        vec3(0.42, 0.32, 0.035),
        0.03,
        mat::HONEY,
    );
    k.block(
        vec3(0.0, 0.62, 0.012),
        vec3(0.37, 0.27, 0.035),
        0.02,
        mat::BOARD,
    );
}

pub(super) fn bell(k: &mut Kit<'_>, swing: f32) {
    k.rod(
        vec3(0.0, -0.08, 0.0),
        vec3(0.0, 0.12, 0.0),
        0.045,
        0.04,
        mat::STICK,
    );
    k.ball(vec3(0.0, 0.22, 0.0), Vec3::splat(0.135), mat::GOLD);
    k.rod(
        vec3(0.0, 0.22, 0.0),
        vec3(0.0, 0.36, 0.0),
        0.13,
        0.18,
        mat::GOLD,
    );
    k.drum(vec3(0.0, 0.46, 0.0), Vec3::Y, 0.235, 0.05, mat::GOLD);
    k.drum(vec3(0.0, 0.487, 0.0), Vec3::Y, 0.19, 0.012, mat::COFFEE);
    k.ball(
        vec3(0.1 * swing, 0.52, 0.0),
        Vec3::splat(0.065),
        mat::GRAPHITE,
    );
}

pub(super) fn trophy(k: &mut Kit<'_>) {
    k.drum(vec3(0.0, 0.06, 0.0), Vec3::Y, 0.2, 0.12, mat::GRAPHITE);
    k.rod(
        vec3(0.0, 0.12, 0.0),
        vec3(0.0, 0.28, 0.0),
        0.06,
        0.05,
        mat::GOLD,
    );
    k.rod(
        vec3(0.0, 0.36, 0.0),
        vec3(0.0, 0.52, 0.0),
        0.13,
        0.21,
        mat::GOLD,
    );
    k.drum(vec3(0.0, 0.66, 0.0), Vec3::Y, 0.24, 0.07, mat::GOLD);
    for s in [-1.0, 1.0] {
        k.arch(
            vec3(s * 0.2, 0.5, 0.0),
            Quat::from_rotation_z(-s * PI / 2.0),
            vec3(0.12, 0.15, 0.3),
            mat::GOLD,
        );
    }
    let star = mat::PLASTIC.glowing(0.6);
    k.ball(vec3(0.0, 0.5, 0.2), vec3(0.07, 0.07, 0.03), star);
}

pub(super) fn shades(k: &mut Kit<'_>) {
    for s in [-1.0, 1.0] {
        let turn = Quat::from_rotation_y(s * 0.34) * Quat::from_rotation_z(-s * 0.1);
        for (r, mat) in [
            (vec3(0.215, 0.165, 0.035), mat::GRAPHITE),
            (vec3(0.19, 0.14, 0.05), mat::LENS),
        ] {
            let c = vec3(s * 0.235, 0.0, 0.0);
            let local = Mat4::from_scale_rotation_translation(r, turn, c);
            k.mesh(MeshKind::Sphere, local, mat);
        }
        k.rod(
            vec3(s * 0.42, 0.05, -0.08),
            vec3(s * 0.72, 0.06, -0.3),
            0.024,
            0.018,
            mat::GRAPHITE,
        );
    }
    k.rod(
        vec3(-0.07, 0.05, 0.03),
        vec3(0.07, 0.05, 0.03),
        0.026,
        0.026,
        mat::GRAPHITE,
    );
}

pub(super) fn popper(k: &mut Kit<'_>) {
    k.rod(
        vec3(0.0, -0.16, 0.0),
        vec3(0.0, 0.24, 0.0),
        0.045,
        0.15,
        mat::CONE,
    );
    k.drum(vec3(0.0, 0.34, 0.0), Vec3::Y, 0.175, 0.06, mat::HONEY);
    k.drum(vec3(0.0, 0.372, 0.0), Vec3::Y, 0.14, 0.012, mat::RUBBER);
}

pub(super) fn nightcap(k: &mut Kit<'_>, sway: f32) {
    k.ball(vec3(0.0, 0.02, 0.0), vec3(0.42, 0.1, 0.38), mat::WOOL);
    k.rod(
        vec3(0.0, 0.08, 0.0),
        vec3(0.06, 0.26, 0.0),
        0.32,
        0.22,
        mat::NIGHT,
    );
    let fold = vec3(0.2, 0.46, 0.02);
    let tip = vec3(0.56 + 0.04 * sway, 0.3 + 0.03 * sway, 0.16);
    k.rod(vec3(0.06, 0.26, 0.0), fold, 0.22, 0.14, mat::NIGHT);
    k.rod(fold, tip, 0.14, 0.05, mat::NIGHT);
    k.ball(tip + vec3(0.05, -0.06, 0.02), Vec3::splat(0.1), mat::WOOL);
}

pub(super) fn skateboard(k: &mut Kit<'_>, spin: f32) {
    let y = 0.17;
    k.block(vec3(0.0, y, 0.0), vec3(0.86, 0.03, 0.27), 0.028, mat::DECK);
    for s in [-1.0, 1.0] {
        k.slab(
            vec3(s * 1.0, y + 0.055, 0.0),
            vec3(0.2, 0.03, 0.26),
            0.028,
            Quat::from_rotation_z(s * 0.38),
            mat::DECK,
        );
        for z in [-0.2, 0.2] {
            let c = vec3(s * 0.62, 0.08, z);
            k.drum(c, Vec3::Z, 0.08, 0.1, mat::HONEY);
            let mark = vec3(spin.cos(), -spin.sin(), 0.0) * 0.045;
            k.ball(c + mark + Vec3::Z * 0.05, Vec3::splat(0.018), mat::GRAPHITE);
        }
    }
    k.shadow(vec3(-0.5, 0.0, 0.0), 0.55, 0.7);
    k.shadow(vec3(0.5, 0.0, 0.0), 0.55, 0.7);
}

pub(super) fn balloon(k: &mut Kit<'_>, hue: usize, sway: f32) {
    let color = [mat::SKY, mat::HONEY, mat::MINT, mat::ROSE][hue % 4];
    let c = vec3(0.1 * sway, 0.66, 0.0);
    k.rod(Vec3::ZERO, c - Vec3::Y * 0.27, 0.01, 0.01, mat::WOOL);
    k.ball(c, vec3(0.2, 0.245, 0.2), color);
    k.rod(c - Vec3::Y * 0.28, c - Vec3::Y * 0.235, 0.045, 0.015, color);
}

pub(super) fn cape(k: &mut Kit<'_>, flutter: f32) {
    let mid = vec3(0.0, 0.05 + 0.06 * flutter, -0.65);
    let end = vec3(0.0, 0.0 - 0.14 * flutter, -1.3);
    k.strip(Vec3::ZERO, mid, [0.3, 0.46], Vec3::Y, 0.1, 0.0, mat::CAPE);
    k.strip(mid, end, [0.46, 0.6], Vec3::Y, 0.08, 0.0, mat::CAPE);
    k.ball(vec3(0.0, 0.02, 0.06), vec3(0.34, 0.07, 0.1), mat::HONEY);
}

fn cord(k: &mut Kit<'_>, points: &[Vec3], r: f32, mat: Material) {
    for pair in points.windows(2) {
        k.rod(pair[0], pair[1], r, r, mat);
    }
}

fn trailing(s: f32, sway: f32) -> [Vec3; 7] {
    [
        vec3(s * 0.2, 0.0, 0.0),
        vec3(s * 0.31, -0.02, 0.0),
        vec3(s * (0.4 + 0.01 * sway), -0.08, -0.02),
        vec3(s * (0.45 + 0.02 * sway), -0.15, -0.08),
        vec3(s * (0.51 + 0.01 * sway), -0.2, -0.18),
        vec3(s * 0.6, -0.23, -0.32),
        vec3(s * 0.72, -0.25, -0.5),
    ]
}

pub(super) fn plug(k: &mut Kit<'_>, sway: f32) {
    cord(k, &trailing(1.0, sway), 0.026, mat::SKY);
    k.block(
        vec3(0.06, 0.0, 0.0),
        vec3(0.1, 0.1, 0.085),
        0.035,
        mat::PLASTIC,
    );
    k.rod(
        vec3(0.14, 0.0, 0.0),
        vec3(0.23, 0.0, 0.0),
        0.06,
        0.036,
        mat::SKY,
    );
    for y in [-0.048, 0.048] {
        k.block(
            vec3(-0.1, y, 0.0),
            vec3(0.07, 0.015, 0.03),
            0.008,
            mat::STEEL,
        );
    }
}

pub(super) fn socket(k: &mut Kit<'_>, sway: f32) {
    cord(k, &trailing(-1.0, sway), 0.026, mat::HONEY);
    k.block(
        vec3(-0.08, 0.0, 0.0),
        vec3(0.12, 0.13, 0.11),
        0.04,
        mat::PLASTIC,
    );
    k.drum(vec3(0.035, 0.0, 0.0), Vec3::X, 0.085, 0.03, mat::GRAPHITE);
    k.rod(
        vec3(-0.18, 0.0, 0.0),
        vec3(-0.24, 0.0, 0.0),
        0.06,
        0.036,
        mat::HONEY,
    );
}

pub(super) fn antenna(k: &mut Kit<'_>, lit: f32) {
    k.block(
        vec3(0.0, 0.06, 0.0),
        vec3(0.15, 0.13, 0.06),
        0.03,
        mat::PLASTIC,
    );
    k.drum(vec3(-0.05, 0.08, 0.058), Vec3::Z, 0.06, 0.02, mat::GRAPHITE);
    k.ball(vec3(0.08, 0.1, 0.06), Vec3::splat(0.026), mat::MINT);
    for s in [-1.0, 1.0] {
        let tip = vec3(s * 0.26, 0.62, 0.0);
        k.rod(vec3(s * 0.05, 0.18, 0.0), tip, 0.02, 0.014, mat::STEEL);
        k.ball(tip, Vec3::splat(0.05), mat::ROSE.glowing(0.7 * lit));
    }
}

pub(super) fn router(k: &mut Kit<'_>, up: f32, blink: f32) {
    k.block(
        vec3(0.0, 0.11, 0.0),
        vec3(0.5, 0.08, 0.24),
        0.05,
        mat::PLASTIC,
    );
    k.block(
        vec3(0.0, 0.11, 0.215),
        vec3(0.42, 0.045, 0.035),
        0.02,
        mat::GRAPHITE,
    );
    for i in 0..4 {
        let color = if up > 0.5 {
            mat::MINT.glowing(0.9)
        } else if i == 0 {
            mat::ROSE.glowing(0.9 * blink)
        } else {
            mat::STEEL
        };
        let at = vec3(-0.27 + 0.18 * i as f32, 0.11, 0.25);
        k.ball(at, Vec3::splat(0.036), color);
    }
    for s in [-1.0, 1.0] {
        let hinge = vec3(s * 0.4, 0.16, -0.18);
        k.rod(
            hinge,
            hinge + vec3(s * 0.08, 0.42, -0.02),
            0.032,
            0.024,
            mat::STEEL,
        );
    }
    k.shadow(Vec3::ZERO, 0.56, 0.75);
}

pub(super) fn tin_can(k: &mut Kit<'_>, sway: f32) {
    k.drum(Vec3::ZERO, Vec3::X, 0.15, 0.26, mat::STEEL);
    k.drum(Vec3::ZERO, Vec3::X, 0.156, 0.16, mat::ROSE);
    k.drum(vec3(-0.128, 0.0, 0.0), Vec3::X, 0.128, 0.012, mat::RUBBER);
    let end = vec3(0.3 + 0.05 * sway, -0.26, 0.03 * sway);
    let string = [
        vec3(0.13, 0.0, 0.0),
        vec3(0.21, -0.02, 0.0),
        vec3(0.27 + 0.01 * sway, -0.08, 0.0),
        vec3(0.29 + 0.03 * sway, -0.17, 0.015 * sway),
        end,
    ];
    cord(k, &string, 0.014, mat::HONEY);
    for s in [-1.0, 0.2, 1.2] {
        let loose = end + vec3(0.035 * s, -0.06, 0.0);
        k.rod(end, loose, 0.009, 0.005, mat::HONEY);
    }
}
