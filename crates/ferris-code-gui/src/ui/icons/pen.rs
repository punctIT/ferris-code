use eframe::egui::{Color32, Painter, Pos2, Shape, Stroke, vec2};
use std::f32::consts::{FRAC_PI_2, PI};

pub(super) struct Pen<'a> {
    pub(super) painter: &'a Painter,
    pub(super) origin: Pos2,
    pub(super) scale: f32,
    pub(super) stroke: Stroke,
    pub(super) color: Color32,
}

pub(super) fn arc(cx: f32, cy: f32, r: f32, a0: f32, a1: f32, n: usize) -> Vec<(f32, f32)> {
    (0..=n)
        .map(|i| {
            let a = a0 + (a1 - a0) * i as f32 / n as f32;
            (cx + a.cos() * r, cy + a.sin() * r)
        })
        .collect()
}

impl Pen<'_> {
    pub(super) fn p(&self, x: f32, y: f32) -> Pos2 {
        self.origin + vec2(x, y) * self.scale
    }

    pub(super) fn line(&self, pts: &[(f32, f32)]) {
        let pts: Vec<Pos2> = pts.iter().map(|&(x, y)| self.p(x, y)).collect();
        self.painter.add(Shape::line(pts, self.stroke));
    }

    pub(super) fn path(&self, pts: Vec<(f32, f32)>, closed: bool) {
        let pts: Vec<Pos2> = pts.into_iter().map(|(x, y)| self.p(x, y)).collect();
        if closed {
            self.painter.add(Shape::closed_line(pts, self.stroke));
        } else {
            self.painter.add(Shape::line(pts, self.stroke));
        }
    }

    pub(super) fn circle(&self, cx: f32, cy: f32, r: f32) {
        self.painter
            .circle_stroke(self.p(cx, cy), r * self.scale, self.stroke);
    }

    pub(super) fn dot(&self, cx: f32, cy: f32, r: f32) {
        self.painter
            .circle_filled(self.p(cx, cy), r * self.scale, self.color);
    }

    pub(super) fn rrect(&self, x: f32, y: f32, w: f32, h: f32, r: f32) {
        let mut pts = Vec::new();
        let corners = [
            (x + w - r, y + r, -FRAC_PI_2),
            (x + w - r, y + h - r, 0.0),
            (x + r, y + h - r, FRAC_PI_2),
            (x + r, y + r, PI),
        ];
        for (cx, cy, a0) in corners {
            pts.extend(arc(cx, cy, r, a0, a0 + FRAC_PI_2, 5));
        }
        self.path(pts, true);
    }
}
