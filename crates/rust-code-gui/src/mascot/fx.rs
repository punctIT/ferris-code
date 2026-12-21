//! Efectele 2D desenate peste mascotă: balonul de gândire, "!", zzz, scânteile și stelele.

use eframe::egui::{Color32, Mesh, Painter, Pos2, Shape, Stroke, pos2, vec2};
use glam::Vec3;

use super::math::{PI, TAU, frac, hash1, mix};
use super::rig::{Anchors, Fx, Pose};

fn rgba(r: u8, g: u8, b: u8, a: f32) -> Color32 {
    Color32::from_rgba_unmultiplied(r, g, b, (a.clamp(0.0, 1.0) * 255.0).round() as u8)
}

/// O linie groasă cu capete rotunde.
fn round_line(p: &Painter, a: Pos2, b: Pos2, width: f32, color: Color32) {
    p.line_segment([a, b], Stroke::new(width, color));
    p.circle_filled(a, width / 2.0, color);
    p.circle_filled(b, width / 2.0, color);
}

/// Un cerc care se stinge spre margine (gradient radial).
fn glow(p: &Painter, c: Pos2, r: f32, inner: Color32, outer: Color32) {
    let mut mesh = Mesh::default();
    mesh.colored_vertex(c, inner);
    let n = 24u32;
    for i in 0..=n {
        let a = TAU * i as f32 / n as f32;
        mesh.colored_vertex(c + vec2(a.cos(), a.sin()) * r, outer);
    }
    for i in 0..n {
        mesh.add_triangle(0, i + 1, i + 2);
    }
    p.add(Shape::mesh(mesh));
}

/// O stea cu patru colțuri (triunghiuri din centru, deci merge și pentru forme concave).
fn star4(p: &Painter, c: Pos2, r: f32, rot: f32, color: Color32) {
    let mut mesh = Mesh::default();
    mesh.colored_vertex(c, color);
    for k in 0..=8u32 {
        let a = rot + k as f32 * PI / 4.0;
        let rr = if k % 2 == 1 { r * 0.36 } else { r };
        mesh.colored_vertex(c + vec2(a.cos(), a.sin()) * rr, color);
    }
    for k in 0..8u32 {
        mesh.add_triangle(0, k + 1, k + 2);
    }
    p.add(Shape::mesh(mesh));
}

/// Desenează efectul pozei. `s` = înălțimea cutiei mascotei, `project` = 3D → ecran.
pub fn paint(
    p: &Painter,
    pose: &Pose,
    anchors: &Anchors,
    project: impl Fn(Vec3) -> Pos2,
    s: f32,
    t: f32,
) {
    match &pose.fx {
        Fx::None => {}
        Fx::Think => {
            let a = project(anchors.above);
            let h = project(anchors.head);
            let (bx, by) = (a.x + 0.3 * s, a.y - 0.3 * s);
            let cloud = Color32::from_rgb(0xED, 0xE9, 0xE4);
            p.circle_filled(
                pos2(mix(h.x, bx, 0.42) + 0.06 * s, mix(h.y, by, 0.42)),
                0.04 * s,
                cloud,
            );
            p.circle_filled(
                pos2(mix(h.x, bx, 0.66) + 0.04 * s, mix(h.y, by, 0.66)),
                0.065 * s,
                cloud,
            );
            p.add(Shape::ellipse_filled(
                pos2(bx, by),
                vec2(0.36 * s, 0.24 * s),
                cloud,
            ));
            for i in 0..3 {
                let alpha = 0.3 + 0.7 * (t * 3.2 - i as f32 * 0.8).sin().max(0.0);
                p.circle_filled(
                    pos2(bx + (i as f32 - 1.0) * 0.16 * s, by),
                    0.045 * s,
                    rgba(20, 19, 18, alpha),
                );
            }
        }
        Fx::Alert { hop } => {
            let a = project(anchors.top);
            let (cx, cy) = (a.x + 0.06 * s, a.y - 0.3 * s - hop * 0.4 * s);
            let ink = Color32::from_rgb(0x14, 0x13, 0x12);
            p.circle_filled(pos2(cx, cy), 0.17 * s, Color32::from_rgb(0xF2, 0xB5, 0x3B));
            round_line(
                p,
                pos2(cx, cy - 0.075 * s),
                pos2(cx, cy + 0.02 * s),
                0.06 * s,
                ink,
            );
            p.circle_filled(pos2(cx, cy + 0.085 * s), 0.033 * s, ink);
        }
        Fx::Zzz => {
            let a = project(anchors.head);
            for i in 0..3 {
                let k = frac(t / 3.2 + i as f32 / 3.0);
                let x = a.x + 0.2 * s + k * 0.4 * s;
                let y = a.y - 0.1 * s - k * 0.8 * s;
                let z = (0.09 + 0.1 * k) * s;
                let color = rgba(181, 175, 168, (k * PI).sin());
                let pts = vec![
                    pos2(x - z / 2.0, y - z / 2.0),
                    pos2(x + z / 2.0, y - z / 2.0),
                    pos2(x - z / 2.0, y + z / 2.0),
                    pos2(x + z / 2.0, y + z / 2.0),
                ];
                p.add(Shape::line(pts, Stroke::new(0.03 * s, color)));
            }
        }
        Fx::Sparks(_) => {
            for &(id, age, at) in &anchors.impacts {
                let life = 1.0 - age / 0.42;
                if age < 0.1 {
                    let c = project(at);
                    glow(
                        p,
                        c,
                        0.16 * s,
                        rgba(255, 236, 180, 1.0 - age / 0.1),
                        rgba(255, 200, 87, 0.0),
                    );
                }
                for i in 0..9 {
                    let fi = i as f32;
                    let h1 = hash1(fi * 7.3 + id * 1.9);
                    let h2 = hash1(fi * 3.7 + id * 5.3);
                    let h3 = hash1(fi * 9.2 + id * 2.1);
                    let ang = TAU * h1;
                    let sp = 0.7 + 0.9 * h2;
                    let v = Vec3::new(ang.cos() * sp, 1.0 + 1.6 * h3, ang.sin() * sp * 0.6 + 0.3);
                    let pos_at = |a: f32| at + v * a + Vec3::new(0.0, -3.2 * a * a, 0.0);
                    let head = project(pos_at(age));
                    let tail = project(pos_at((age - 0.035).max(0.0)));
                    p.line_segment(
                        [tail, head],
                        Stroke::new(0.022 * s, rgba(255, 200, 87, life)),
                    );
                    p.line_segment(
                        [tail, head],
                        Stroke::new(0.008 * s, rgba(255, 248, 230, life)),
                    );
                }
            }
        }
        Fx::Party { age, id } => {
            let life = 1.0 - age / 1.9;
            if life <= 0.0 {
                return;
            }
            let colors = [
                Color32::from_rgb(0xFF, 0xC8, 0x57),
                Color32::from_rgb(0x8D, 0xBD, 0xE8),
                Color32::from_rgb(0x9A, 0xD4, 0x8A),
                Color32::from_rgb(0xF0, 0x85, 0x52),
            ];
            let alpha = (life * 2.0).min(1.0);
            for i in 0..14 {
                let fi = i as f32;
                let h1 = hash1(fi * 4.1 + id * 1.3);
                let h2 = hash1(fi * 6.7 + id * 2.9);
                let ang = TAU * fi / 14.0 + h1 * 0.4;
                let sp = 1.2 + 0.9 * h2;
                let v = Vec3::new(ang.cos() * sp, ang.sin() * sp * 0.75 + 0.9, 0.3 * h1);
                let pos =
                    project(anchors.center + v * *age + Vec3::new(0.0, -1.6 * age * age, 0.0));
                star4(
                    p,
                    pos,
                    (0.05 + 0.035 * h2) * s,
                    age * 4.0 + fi,
                    colors[i % 4].gamma_multiply(alpha),
                );
            }
        }
    }
}
