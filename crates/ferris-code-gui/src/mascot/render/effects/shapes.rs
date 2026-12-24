use eframe::egui::{Color32, Mesh, Painter, Pos2, Shape, Stroke, Vec2, pos2, vec2};

use crate::mascot::motion::math::{PI, TAU};
use crate::ui::theme::{blend, hex};

macro_rules! tones {
    ($($name:ident: $dark:literal, $light:literal;)*) => {
        $(pub(super) fn $name() -> Color32 {
            blend(hex($dark), hex($light))
        })*
    };
}

tones! {
    cloud: 0xEDE9E4, 0xDDD3C5;
    pale:  0xEDE9E4, 0x6B625A;
    honey: 0xFFC857, 0xD18D12;
    sky:   0x8DBDE8, 0x3F7FB8;
    mint:  0x9AD48A, 0x4E9440;
    ember: 0xF08552, 0xD65A24;
    rose:  0xF2758C, 0xD9506A;
}

pub(super) const INK: Color32 = Color32::from_rgb(0x14, 0x13, 0x12);

pub(super) fn party(i: usize) -> Color32 {
    [honey(), sky(), mint(), ember()][i % 4]
}

pub(super) fn rgba(r: u8, g: u8, b: u8, a: f32) -> Color32 {
    Color32::from_rgba_unmultiplied(r, g, b, (a.clamp(0.0, 1.0) * 255.0).round() as u8)
}

pub(super) fn round_line(p: &Painter, a: Pos2, b: Pos2, width: f32, color: Color32) {
    p.line_segment([a, b], Stroke::new(width, color));
    p.circle_filled(a, width / 2.0, color);
    p.circle_filled(b, width / 2.0, color);
}

fn fan(p: &Painter, c: Pos2, inner: Color32, rim: impl Iterator<Item = (Vec2, Color32)>) {
    let mut mesh = Mesh::default();
    mesh.colored_vertex(c, inner);
    for (offset, color) in rim {
        mesh.colored_vertex(c + offset, color);
    }
    for i in 1..mesh.vertices.len() as u32 - 1 {
        mesh.add_triangle(0, i, i + 1);
    }
    p.add(Shape::mesh(mesh));
}

pub(super) fn glow(p: &Painter, c: Pos2, r: f32, inner: Color32, outer: Color32) {
    fan(
        p,
        c,
        inner,
        (0..=24).map(|i| (Vec2::angled(TAU * i as f32 / 24.0) * r, outer)),
    );
}

pub(super) fn star4(p: &Painter, c: Pos2, r: f32, rot: f32, color: Color32) {
    fan(
        p,
        c,
        color,
        (0..=8).map(|k| {
            let reach = if k % 2 == 1 { r * 0.36 } else { r };
            (Vec2::angled(rot + k as f32 * PI / 4.0) * reach, color)
        }),
    );
}

pub(super) fn heart(p: &Painter, c: Pos2, r: f32, color: Color32) {
    fan(
        p,
        c,
        color,
        (0..=28).map(|i| {
            let (s, c) = (TAU * i as f32 / 28.0).sin_cos();
            let c2 = (2.0 * TAU * i as f32 / 28.0).cos();
            let c3 = (3.0 * TAU * i as f32 / 28.0).cos();
            let y = 0.81 * c - 0.31 * c2 - 0.13 * c3;
            (vec2(s * s * s, -y) * r, color)
        }),
    );
}

pub(super) fn note(p: &Painter, c: Pos2, r: f32, double: bool, color: Color32) {
    let stem = |x: f32| {
        p.add(Shape::ellipse_filled(
            pos2(x, c.y + r * 0.7),
            vec2(r * 0.42, r * 0.32),
            color,
        ));
        let top = pos2(x + r * 0.34, c.y - r * 0.8);
        p.line_segment(
            [pos2(x + r * 0.34, c.y + r * 0.65), top],
            Stroke::new(r * 0.2, color),
        );
        top
    };
    if double {
        let (a, b) = (stem(c.x - r * 0.6), stem(c.x + r * 0.5));
        p.line_segment([a, b], Stroke::new(r * 0.42, color));
    } else {
        let a = stem(c.x - r * 0.2);
        p.line_segment(
            [a, a + vec2(r * 0.5, r * 0.5)],
            Stroke::new(r * 0.28, color),
        );
    }
}
