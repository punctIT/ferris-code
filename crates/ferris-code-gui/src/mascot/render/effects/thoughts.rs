use eframe::egui::{Color32, Pos2, Shape, Stroke, Vec2, pos2, vec2};
use glam::Vec3;

use crate::mascot::motion::math::{PI, TAU, back_out, frac, mix, sstep};
use crate::mascot::render::effects::Stage;
use crate::mascot::render::effects::shapes::{
    INK, cloud, ember, heart, honey, note, pale, rgba, rose, round_line, sky, star4,
};

impl<P: Fn(Vec3) -> Pos2> Stage<'_, P> {
    fn cloud(&self) -> Pos2 {
        let a = self.at(self.anchors.above);
        let h = self.at(self.anchors.head);
        let s = self.s;
        let c = pos2(a.x + 0.3 * s, a.y - 0.3 * s);
        for (k, dx, r) in [(0.42, 0.06, 0.04), (0.66, 0.04, 0.065)] {
            self.p.circle_filled(
                pos2(mix(h.x, c.x, k) + dx * s, mix(h.y, c.y, k)),
                r * s,
                cloud(),
            );
        }
        self.p
            .add(Shape::ellipse_filled(c, vec2(0.36 * s, 0.24 * s), cloud()));
        c
    }

    pub(super) fn think(&self) {
        let c = self.cloud();
        for i in 0..3 {
            let alpha = 0.3 + 0.7 * (self.t * 3.2 - i as f32 * 0.8).sin().max(0.0);
            self.p.circle_filled(
                c + vec2((i as f32 - 1.0) * 0.16 * self.s, 0.0),
                0.045 * self.s,
                rgba(20, 19, 18, alpha),
            );
        }
    }

    pub(super) fn alert(&self, hop: f32) {
        let s = self.s;
        let a = self.at(self.anchors.top);
        let c = pos2(a.x + 0.06 * s, a.y - 0.3 * s - hop * 0.4 * s);
        self.p
            .circle_filled(c, 0.17 * s, Color32::from_rgb(0xF2, 0xB5, 0x3B));
        round_line(
            self.p,
            c - vec2(0.0, 0.075 * s),
            c + vec2(0.0, 0.02 * s),
            0.06 * s,
            INK,
        );
        self.p
            .circle_filled(c + vec2(0.0, 0.085 * s), 0.033 * s, INK);
    }

    pub(super) fn zzz(&self) {
        let s = self.s;
        let a = self.at(self.anchors.head);
        self.risers(3, 3.2, |r| {
            let c = pos2(a.x + (0.2 + r.k * 0.4) * s, a.y - (0.1 + r.k * 0.8) * s);
            let z = (0.045 + 0.05 * r.k) * s;
            let color = pale().gamma_multiply(0.75 * (r.k * PI).sin());
            let pts = vec![
                c + vec2(-z, -z),
                c + vec2(z, -z),
                c + vec2(-z, z),
                c + vec2(z, z),
            ];
            self.p.add(Shape::line(pts, Stroke::new(0.03 * s, color)));
        });
    }

    pub(super) fn signal(&self, bars: f32, lost: f32) {
        let s = self.s;
        let top = self.at(self.anchors.top);
        let base = pos2(top.x, top.y - 0.14 * s);
        let faint = 1.0 - 0.35 * sstep(0.0, 1.0, lost);
        let tint = |lit: f32| pale().gamma_multiply(mix(0.28, faint, lit));
        self.p.circle_filled(base, 0.04 * s, tint(1.0));
        for i in 0..3 {
            let lit = sstep(0.0, 1.0, bars - i as f32) * (1.0 - 0.8 * sstep(0.0, 1.0, lost));
            let r = (0.13 + 0.105 * i as f32) * s;
            let arc = (0..=14)
                .map(|k| base + Vec2::angled(-PI / 2.0 + (k as f32 / 7.0 - 1.0) * PI / 4.0) * r)
                .collect();
            self.p
                .add(Shape::line(arc, Stroke::new(0.05 * s, tint(lit))));
        }
        if lost > 0.0 {
            let r = 0.115 * s * back_out(lost);
            let c = base + vec2(0.2, -0.04) * s;
            self.p.circle_filled(c, r, rose());
            for turn in [PI / 4.0, 3.0 * PI / 4.0] {
                let arm = Vec2::angled(turn) * r * 0.42;
                round_line(self.p, c - arm, c + arm, r * 0.24, Color32::WHITE);
            }
        }
    }

    pub(super) fn questions(&self) {
        let s = self.s;
        let c = self.at(self.anchors.top);
        self.risers(3, 3.0, |r| {
            let lane = [0.12, -0.38, 0.5][r.index];
            let wobble = 0.05 * (self.t * 3.0 + r.seed).sin();
            let at = c + vec2((lane + wobble) * s, (0.02 - 0.55 * r.k) * s);
            let color = [pale(), honey(), sky()][r.index].gamma_multiply(r.alpha);
            self.text(at, 0.34, "?", color);
        });
    }

    pub(super) fn dream(&self) {
        const EACH: f32 = 2.6;
        let c = self.cloud();
        let s = self.s;
        let u = self.t / EACH;
        let k = frac(u);
        let size = back_out(k / 0.2) * (1.0 - sstep(0.85, 1.0, k));
        let bob = c + vec2(0.0, 0.02 * (self.t * 3.0).sin() * s);
        match u as usize % 4 {
            0 => heart(self.p, bob, 0.15 * s * size, rose()),
            1 => {
                star4(self.p, bob, 0.17 * s * size, self.t * 0.8, honey());
            }
            2 => {
                let r = 0.12 * s * size;
                for i in 0..8 {
                    let dir = Vec2::angled(TAU * i as f32 / 8.0 + self.t);
                    self.p.circle_filled(bob + dir * r, r * 0.28, ember());
                }
                self.p
                    .circle_stroke(bob, r * 0.75, Stroke::new(r * 0.5, ember()));
            }
            _ => {
                let ink = Color32::from_rgb(0x4B, 0x7F, 0xB5);
                note(self.p, bob, 0.12 * s * size, true, ink);
            }
        }
    }

    pub(super) fn snot(&self, size: f32, pop: f32) {
        let s = self.s;
        let c = self.at(self
            .anchors
            .impacts
            .first()
            .map_or(self.anchors.head, |i| i.2));
        if (0.0..1.0).contains(&pop) {
            for i in 0..7 {
                let dir = Vec2::angled(TAU * i as f32 / 7.0);
                self.p.line_segment(
                    [
                        c + dir * (0.2 + 0.12 * pop) * s,
                        c + dir * (0.26 + 0.18 * pop) * s,
                    ],
                    Stroke::new(0.025 * s, rgba(190, 225, 250, 1.0 - pop)),
                );
            }
        } else if size > 0.01 {
            let r = 0.24 * s * size;
            let at = c + vec2(r * 0.7, -r * 0.15);
            self.p.circle_filled(at, r, rgba(190, 225, 250, 0.38));
            self.p
                .circle_stroke(at, r, Stroke::new(0.018 * s, rgba(225, 242, 255, 0.85)));
            self.p.circle_filled(
                at + vec2(-0.35, -0.38) * r,
                0.17 * r,
                rgba(255, 255, 255, 0.9),
            );
        }
    }
}
