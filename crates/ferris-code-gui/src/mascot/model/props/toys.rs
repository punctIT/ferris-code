use glam::{Mat4, Quat, Vec3, vec3};

use crate::mascot::model::props::kit::Kit;
use crate::mascot::model::scene::rig::MeshKind;
use crate::mascot::model::shapes::material::{self as mat};
use crate::mascot::motion::math::PI;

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
