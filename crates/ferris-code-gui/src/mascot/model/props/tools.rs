use glam::{Quat, Vec3, vec3};

use crate::mascot::model::props::CRATE_HALF;
use crate::mascot::model::props::kit::Kit;
use crate::mascot::model::shapes::material::{self as mat};
use crate::mascot::motion::math::{TAU, nrm};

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
