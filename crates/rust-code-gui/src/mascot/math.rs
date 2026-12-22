use glam::Vec3;

pub const TAU: f32 = std::f32::consts::TAU;
pub const PI: f32 = std::f32::consts::PI;

pub fn clamp(x: f32, a: f32, b: f32) -> f32 {
    x.max(a).min(b)
}

pub fn mix(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

pub fn sstep(a: f32, b: f32, x: f32) -> f32 {
    let t = clamp((x - a) / (b - a), 0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

pub fn frac(x: f32) -> f32 {
    x - x.floor()
}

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

pub fn wander(t: f32, seed: f32) -> f32 {
    vnoise(t + seed * 17.31) * 2.0 - 1.0
}

pub fn bump(x: f32, a: f32, b: f32) -> f32 {
    if x > a && x < b {
        ((x - a) / (b - a) * PI).sin()
    } else {
        0.0
    }
}

pub fn nrm(v: Vec3) -> Vec3 {
    let l = v.length();
    if l > 0.0 { v / l } else { v }
}

pub fn rot_axis(v: Vec3, k: Vec3, a: f32) -> Vec3 {
    let (s, c) = a.sin_cos();
    v * c + k.cross(v) * s + k * (k.dot(v) * (1.0 - c))
}

pub fn back_out(x: f32) -> f32 {
    let q = clamp(x, 0.0, 1.0) - 1.0;
    1.0 + 2.70158 * q * q * q + 1.70158 * q * q
}

pub fn angle_between(from: f32, to: f32) -> f32 {
    (to - from + PI).rem_euclid(TAU) - PI
}

pub fn window(x: f32, a: f32, b: f32, ease: f32) -> f32 {
    sstep(a, a + ease, x) * (1.0 - sstep(b - ease, b, x))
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
        assert!(back_out(0.0).abs() < 1e-5);
        assert!((back_out(1.0) - 1.0).abs() < 1e-5);
        assert!((angle_between(0.1, 0.1 + TAU + 0.2) - 0.2).abs() < 1e-5);
        assert_eq!(window(0.5, 0.0, 1.0, 0.2), 1.0);
        let r = rot_axis(Vec3::X, Vec3::Y, PI / 2.0);
        assert!((r - Vec3::new(0.0, 0.0, -1.0)).length() < 1e-5);
    }
}
