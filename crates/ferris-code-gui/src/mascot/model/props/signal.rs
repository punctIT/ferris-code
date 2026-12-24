use glam::{Vec3, vec3};

use crate::mascot::model::props::kit::Kit;
use crate::mascot::model::shapes::material::{self as mat, Material};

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
