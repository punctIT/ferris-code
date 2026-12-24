use glam::{Mat4, Vec3, Vec4};

use crate::mascot::motion::math::PI;

pub const CAM_EYE: Vec3 = Vec3::new(0.0, 1.25, 4.3);
const CAM_TARGET: Vec3 = Vec3::new(0.0, 0.66, 0.0);
const CAM_FOV: f32 = 22.0 * PI / 180.0;

pub const MARGIN_X: f32 = 0.15;
pub const MARGIN_TOP: f32 = 1.1;
pub const MARGIN_BOTTOM: f32 = 0.15;

fn frustum(l: f32, r: f32, b: f32, t: f32, n: f32, f: f32) -> Mat4 {
    Mat4::from_cols(
        Vec4::new(2.0 * n / (r - l), 0.0, 0.0, 0.0),
        Vec4::new(0.0, 2.0 * n / (t - b), 0.0, 0.0),
        Vec4::new((r + l) / (r - l), (t + b) / (t - b), -f / (f - n), -1.0),
        Vec4::new(0.0, 0.0, -f * n / (f - n), 0.0),
    )
}

pub fn view_proj() -> Mat4 {
    let n = 0.5;
    let t0 = n * (CAM_FOV / 2.0).tan();
    let r0 = t0 * 2.0;
    let proj = frustum(
        -r0 * (1.0 + 2.0 * MARGIN_X),
        r0 * (1.0 + 2.0 * MARGIN_X),
        -t0 * (1.0 + 2.0 * MARGIN_BOTTOM),
        t0 * (1.0 + 2.0 * MARGIN_TOP),
        n,
        40.0,
    );
    proj * glam::camera::rh::view::look_at_mat4(CAM_EYE, CAM_TARGET, Vec3::Y)
}
