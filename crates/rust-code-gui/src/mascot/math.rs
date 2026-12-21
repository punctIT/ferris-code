//! Funcții mici de animație (aceleași ca în `assets/mascot/ferris3d.js`).

use glam::Vec3;

pub const TAU: f32 = std::f32::consts::TAU;
pub const PI: f32 = std::f32::consts::PI;

pub fn clamp(x: f32, a: f32, b: f32) -> f32 {
    x.max(a).min(b)
}

pub fn mix(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

/// smoothstep
pub fn sstep(a: f32, b: f32, x: f32) -> f32 {
    let t = clamp((x - a) / (b - a), 0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

pub fn frac(x: f32) -> f32 {
    x - x.floor()
}

/// Zgomot determinist în [0, 1) (calculat în f64, ca în JavaScript).
pub fn hash1(n: f32) -> f32 {
    let v = (f64::from(n) * 127.1 + 311.7).sin() * 43_758.545_3;
    (v - v.floor()) as f32
}

pub fn vnoise(x: f32) -> f32 {
    let i = x.floor();
    let f = x - i;
    let u = f * f * (3.0 - 2.0 * f);
    mix(hash1(i), hash1(i + 1.0), u)
}

/// O mișcare lentă și neregulată în [-1, 1].
pub fn wander(t: f32, seed: f32) -> f32 {
    vnoise(t + seed * 17.31) * 2.0 - 1.0
}

/// O "cocoașă" de sinus între `a` și `b`, zero în rest.
pub fn bump(x: f32, a: f32, b: f32) -> f32 {
    if x > a && x < b {
        ((x - a) / (b - a) * PI).sin()
    } else {
        0.0
    }
}

/// Normalizare care lasă vectorul zero neschimbat.
pub fn nrm(v: Vec3) -> Vec3 {
    let l = v.length();
    if l > 0.0 { v / l } else { v }
}

/// Rotește `v` în jurul axei `k` (unitară) cu unghiul `a` (Rodrigues).
pub fn rot_axis(v: Vec3, k: Vec3, a: f32) -> Vec3 {
    let (s, c) = a.sin_cos();
    v * c + k.cross(v) * s + k * (k.dot(v) * (1.0 - c))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn helpers_behave() {
        assert!((sstep(0.0, 1.0, 0.5) - 0.5).abs() < 1e-6);
        assert_eq!(bump(2.0, 0.0, 1.0), 0.0);
        let h = hash1(3.0);
        assert!((0.0..1.0).contains(&h));
        let r = rot_axis(Vec3::X, Vec3::Y, PI / 2.0);
        assert!((r - Vec3::new(0.0, 0.0, -1.0)).length() < 1e-5);
    }
}
