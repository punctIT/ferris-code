use bytemuck::{Pod, Zeroable};
use glam::Vec3;

use crate::mascot::motion::math::{PI, TAU, nrm};

#[repr(C)]
#[derive(Clone, Copy, Debug, Pod, Zeroable)]
pub struct Vertex {
    pub pos: [f32; 3],
    pub nrm: [f32; 3],
    pub t: f32,
}

pub struct MeshData {
    pub vertices: Vec<Vertex>,
    pub indices: Vec<u32>,
}

fn v(pos: Vec3, nrm: Vec3, t: f32) -> Vertex {
    Vertex {
        pos: pos.to_array(),
        nrm: nrm.to_array(),
        t,
    }
}

fn grid_indices(rows: u32, cols: u32) -> Vec<u32> {
    let mut idx = Vec::with_capacity((rows * cols * 6) as usize);
    for j in 0..rows {
        for i in 0..cols {
            let a = j * (cols + 1) + i;
            let b = a + cols + 1;
            idx.extend([a, b, a + 1, a + 1, b, b + 1]);
        }
    }
    idx
}

pub fn sphere(nu: u32, nv: u32) -> MeshData {
    let mut vertices = Vec::new();
    for j in 0..=nv {
        let ph = -PI / 2.0 + PI * j as f32 / nv as f32;
        let (sp, cp) = ph.sin_cos();
        for i in 0..=nu {
            let th = TAU * i as f32 / nu as f32;
            let p = Vec3::new(th.sin() * cp, sp, th.cos() * cp);
            vertices.push(v(p, p, 0.0));
        }
    }
    MeshData {
        vertices,
        indices: grid_indices(nv, nu),
    }
}

pub fn capsule(nr: u32, ny: u32, nc: u32) -> MeshData {
    let mut rings: Vec<(f32, f32, f32)> = Vec::new();
    for k in (1..=nc).rev() {
        let ph = k as f32 / nc as f32 * (PI / 2.0);
        rings.push((0.0, -ph.sin(), ph.cos()));
    }
    for k in 0..=ny {
        rings.push((k as f32 / ny as f32, 0.0, 1.0));
    }
    for k in 1..=nc {
        let ph = k as f32 / nc as f32 * (PI / 2.0);
        rings.push((1.0, ph.sin(), ph.cos()));
    }
    let mut vertices = Vec::new();
    for &(t, y, r) in &rings {
        for i in 0..=nr {
            let th = TAU * i as f32 / nr as f32;
            vertices.push(v(Vec3::new(th.cos() * r, y, th.sin() * r), Vec3::ZERO, t));
        }
    }
    MeshData {
        vertices,
        indices: grid_indices(rings.len() as u32 - 1, nr),
    }
}

const SPIKE_A: f32 = 0.2;
const SPIKE_H: f32 = 0.26;

fn spikes() -> Vec<Vec3> {
    let mut list = Vec::new();
    let mut ring = |ph: f32, n: u32, off: f32, keep_face: f32| {
        for i in 0..n {
            let th = off + TAU * i as f32 / n as f32;
            if th.sin().atan2(th.cos()).abs() < keep_face {
                continue;
            }
            list.push(Vec3::new(
                th.sin() * ph.cos(),
                ph.sin(),
                th.cos() * ph.cos(),
            ));
        }
    };
    ring(0.3, 18, 0.0, 0.75);
    ring(0.78, 14, TAU / 28.0, 0.95);
    ring(1.22, 6, 0.0, 1.6);
    list
}

fn shell_point(spikes: &[Vec3], th: f32, ph: f32) -> Vec3 {
    let (sp, cp) = ph.sin_cos();
    let n = Vec3::new(th.sin() * cp, sp, th.cos() * cp);
    let cos_a = SPIKE_A.cos();
    let mut d: f32 = 0.0;
    for s in spikes {
        let c = n.dot(*s);
        if c > cos_a {
            d = d.max((1.0 - c.min(1.0).acos() / SPIKE_A).powf(1.4));
        }
    }
    let p = if sp >= 0.0 {
        Vec3::new(th.sin() * cp, sp * 0.66, th.cos() * cp * 0.8)
    } else {
        let hf = cp.max(0.0).powf(0.35);
        Vec3::new(th.sin() * hf, sp * 0.16, th.cos() * hf * 0.8)
    };
    p * (1.0 + SPIKE_H * d)
}

pub fn shell() -> MeshData {
    let (nu, nv) = (240u32, 110u32);
    let spikes = spikes();
    let rows: Vec<f32> = (1..nv)
        .map(|j| (PI / 2.0) * (-1.0 + 2.0 * j as f32 / nv as f32))
        .collect();

    let mut pos = vec![shell_point(&spikes, 0.0, -PI / 2.0)];
    for &ph in &rows {
        for i in 0..nu {
            pos.push(shell_point(&spikes, -PI + TAU * i as f32 / nu as f32, ph));
        }
    }
    pos.push(shell_point(&spikes, 0.0, PI / 2.0));

    let top = 1 + rows.len() as u32 * nu;
    let last = 1 + (rows.len() as u32 - 1) * nu;
    let mut idx = Vec::new();
    for i in 0..nu {
        idx.extend([0, 1 + (i + 1) % nu, 1 + i]);
    }
    for j in 0..rows.len() as u32 - 1 {
        for i in 0..nu {
            let a = 1 + j * nu + i;
            let b = 1 + j * nu + (i + 1) % nu;
            let (c, d) = (a + nu, b + nu);
            idx.extend([a, b, c, b, d, c]);
        }
    }
    for i in 0..nu {
        idx.extend([last + i, last + (i + 1) % nu, top]);
    }

    let mut normals = vec![Vec3::ZERO; pos.len()];
    let mut volume = 0.0;
    for tri in idx.as_chunks::<3>().0 {
        let (a, b, c) = (
            pos[tri[0] as usize],
            pos[tri[1] as usize],
            pos[tri[2] as usize],
        );
        let n = (b - a).cross(c - a);
        volume += a.dot(b.cross(c));
        for &i in tri {
            normals[i as usize] += n;
        }
    }
    let sign = if volume < 0.0 { -1.0 } else { 1.0 };
    let vertices = pos
        .iter()
        .zip(&normals)
        .map(|(p, n)| v(*p, nrm(*n) * sign, 0.0))
        .collect();
    MeshData {
        vertices,
        indices: idx,
    }
}

pub fn slab(n: u32) -> MeshData {
    let polar: Vec<(f32, f32)> = [-1.0f32, 1.0]
        .into_iter()
        .flat_map(|s| {
            (0..=n).map(move |k| {
                let a = k as f32 / n as f32 * (PI / 2.0);
                (s, if s < 0.0 { a - PI / 2.0 } else { a })
            })
        })
        .collect();
    let around: Vec<(f32, f32, f32)> = [(1.0f32, 1.0f32), (-1.0, 1.0), (-1.0, -1.0), (1.0, -1.0)]
        .into_iter()
        .enumerate()
        .flat_map(|(q, (sx, sz))| {
            (0..=n).map(move |k| (sx, sz, (q as f32 + k as f32 / n as f32) * (PI / 2.0)))
        })
        .collect();
    let mut vertices = Vec::new();
    for &(sy, ph) in &polar {
        for &(sx, sz, th) in around.iter().chain(around.first()) {
            let dir = Vec3::new(th.cos() * ph.cos(), ph.sin(), th.sin() * ph.cos());
            vertices.push(v(Vec3::new(sx, sy, sz), dir, 0.0));
        }
    }
    let mut indices = grid_indices(polar.len() as u32 - 1, around.len() as u32);
    for sy in [-1.0, 1.0] {
        let base = vertices.len() as u32;
        for (sx, sz) in [(1.0, 1.0), (-1.0, 1.0), (-1.0, -1.0), (1.0, -1.0)] {
            vertices.push(v(Vec3::new(sx, sy, sz), Vec3::Y * sy, 0.0));
        }
        indices.extend([base, base + 1, base + 2, base, base + 2, base + 3]);
    }
    MeshData { vertices, indices }
}

pub fn drum(nu: u32) -> MeshData {
    const EDGE: f32 = 0.93;
    let profile = [
        (0.0, -1.0, 0.0, -1.0),
        (EDGE, -1.0, 0.0, -1.0),
        (1.0, -EDGE, 1.0, 0.0),
        (1.0, EDGE, 1.0, 0.0),
        (EDGE, 1.0, 0.0, 1.0),
        (0.0, 1.0, 0.0, 1.0),
    ];
    let mut vertices = Vec::new();
    for (r, y, nr, ny) in profile {
        for i in 0..=nu {
            let (s, c) = (TAU * i as f32 / nu as f32).sin_cos();
            vertices.push(v(
                Vec3::new(c * r, y, s * r),
                Vec3::new(c * nr, ny, s * nr),
                0.0,
            ));
        }
    }
    MeshData {
        vertices,
        indices: grid_indices(profile.len() as u32 - 1, nu),
    }
}

pub const ARCH_TUBE: f32 = 0.1;

pub fn arch(along: u32, around: u32) -> MeshData {
    let mut vertices = Vec::new();
    for j in 0..=along {
        let (s, c) = (PI * j as f32 / along as f32).sin_cos();
        let out = Vec3::new(c, s, 0.0);
        for i in 0..=around {
            let (ts, tc) = (TAU * i as f32 / around as f32).sin_cos();
            let n = out * tc + Vec3::Z * ts;
            vertices.push(v(out + n * ARCH_TUBE, n, 0.0));
        }
    }
    MeshData {
        vertices,
        indices: grid_indices(along, around),
    }
}

pub fn ground() -> MeshData {
    let corners = [(-5.0, -5.0), (5.0, -5.0), (5.0, 5.0), (-5.0, 5.0)];
    MeshData {
        vertices: corners
            .iter()
            .map(|&(x, z)| v(Vec3::new(x, 0.0, z), Vec3::Y, 0.0))
            .collect(),
        indices: vec![0, 1, 2, 0, 2, 3],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn meshes_are_consistent() {
        for m in [
            sphere(40, 28),
            capsule(22, 8, 6),
            slab(4),
            drum(36),
            arch(28, 12),
            shell(),
            ground(),
        ] {
            assert_eq!(m.indices.len() % 3, 0);
            let n = m.vertices.len() as u32;
            assert!(m.indices.iter().all(|&i| i < n));
        }
    }

    #[test]
    fn shell_normals_point_out() {
        let m = shell();
        let top = m.vertices.last().unwrap();
        assert!(top.nrm[1] > 0.9);
    }
}
