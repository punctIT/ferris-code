use eframe::egui::{Color32, Pos2, Shape, Stroke, Vec2, pos2, vec2};
use glam::Vec3;

use crate::mascot::motion::math::{PI, TAU, back_out, bump, hash1, sstep};
use crate::mascot::render::effects::Stage;
use crate::mascot::render::effects::shapes::{
    ember, glow, heart, honey, mint, note, pale, party, rgba, rose, round_line, sky, star4,
};

impl<P: Fn(Vec3) -> Pos2> Stage<'_, P> {
    pub(super) fn sparks(&self) {
        let s = self.s;
        for &(id, age, at) in &self.anchors.impacts {
            let life = 1.0 - age / 0.42;
            if age < 0.1 {
                glow(
                    self.p,
                    self.at(at),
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
                let head = self.at(pos_at(age));
                let tail = self.at(pos_at((age - 0.035).max(0.0)));
                self.p.line_segment(
                    [tail, head],
                    Stroke::new(0.022 * s, rgba(255, 200, 87, life)),
                );
                self.p.line_segment(
                    [tail, head],
                    Stroke::new(0.008 * s, rgba(255, 248, 230, life)),
                );
            }
        }
    }

    pub(super) fn party(&self, age: f32, id: f32) {
        let life = 1.0 - age / 1.9;
        if life <= 0.0 {
            return;
        }
        let alpha = (life * 2.0).min(1.0);
        for i in 0..14 {
            let fi = i as f32;
            let h1 = hash1(fi * 4.1 + id * 1.3);
            let h2 = hash1(fi * 6.7 + id * 2.9);
            let ang = TAU * fi / 14.0 + h1 * 0.4;
            let sp = 1.2 + 0.9 * h2;
            let v = Vec3::new(ang.cos() * sp, ang.sin() * sp * 0.75 + 0.9, 0.3 * h1);
            let fall = Vec3::new(0.0, -1.6 * age * age, 0.0);
            star4(
                self.p,
                self.at(self.anchors.center + v * age + fall),
                (0.05 + 0.035 * h2) * self.s,
                age * 4.0 + fi,
                party(i).gamma_multiply(alpha),
            );
        }
    }

    pub(super) fn code(&self) {
        const GLYPHS: [&str; 8] = ["{ }", "</>", "fn", ";", "&&", "=>", "0x", "mut"];
        let s = self.s;
        let c = pos2(self.at(self.anchors.prop).x, self.at(self.anchors.top).y);
        self.risers(4, 3.6, |r| {
            let lane = [-0.42, 0.5, 0.04, 0.86][r.index];
            let drift = 0.05 * (r.k * 5.0 + r.seed).sin();
            let at = c + vec2((lane + drift) * s, (0.02 - 0.72 * r.k) * s);
            let nth = r.seed as usize;
            let glyph = GLYPHS[(nth * 3 + nth / 8) % 8];
            let color = [sky(), honey(), mint(), ember()][(nth + nth / 4) % 4];
            self.text(at, 0.2, glyph, color.gamma_multiply(r.alpha));
        });
    }

    pub(super) fn notes(&self) {
        let s = self.s;
        let c = self.at(self.anchors.head);
        self.risers(4, 2.8, |r| {
            let way = if r.index % 2 == 0 { 1.0 } else { -1.0 };
            let sway = 0.08 * (r.k * 9.0 + r.seed).sin();
            let at = c + vec2(
                (way * (0.62 + 0.35 * r.k) + sway) * s,
                (0.05 - 0.85 * r.k) * s,
            );
            let color = party(r.seed as usize).gamma_multiply(r.alpha);
            note(self.p, at, 0.1 * s, r.index % 3 == 0, color);
        });
    }

    pub(super) fn steam(&self) {
        let s = self.s;
        let c = self.at(self.anchors.prop);
        self.risers(3, 2.4, |r| {
            let x = (r.index as f32 - 1.0) * 0.07 * s;
            let line = (0..=8)
                .map(|i| {
                    let q = i as f32 / 8.0;
                    let y = -(0.04 + r.k * 0.42 + q * 0.2) * s;
                    let wave = 0.035 * (q * 5.0 + self.t * 3.0 + r.seed).sin() * s;
                    c + vec2(x + wave, y)
                })
                .collect();
            let color = pale().gamma_multiply(0.55 * r.alpha);
            self.p.add(Shape::line(line, Stroke::new(0.03 * s, color)));
        });
    }

    pub(super) fn score(&self) {
        let s = self.s;
        let c = self.at(self.anchors.top);
        self.risers(3, 2.4, |r| {
            let lane = [0.55, -0.6, 0.12][r.index];
            let pop = back_out(r.k / 0.25);
            let at = c + vec2(lane * s, (0.02 - 0.5 * r.k) * s);
            match r.seed as usize % 3 {
                0 => {
                    let turn = (self.t * 6.0 + r.seed).cos().abs().max(0.25);
                    let size = vec2(0.1 * turn, 0.1) * s * pop;
                    let coin = honey().gamma_multiply(r.alpha);
                    let edge = Color32::from_rgb(0xC9, 0x8A, 0x1E).gamma_multiply(r.alpha);
                    self.p.add(Shape::ellipse_filled(at, size, edge));
                    self.p.add(Shape::ellipse_filled(at, size * 0.68, coin));
                }
                1 => heart(self.p, at, 0.12 * s * pop, rose().gamma_multiply(r.alpha)),
                _ => self.text(at, 0.22, "+1", mint().gamma_multiply(r.alpha)),
            }
        });
    }

    pub(super) fn shine(&self, power: f32) {
        if power <= 0.01 {
            return;
        }
        let s = self.s;
        let c = self.at(self.anchors.prop);
        glow(
            self.p,
            c,
            0.62 * s,
            rgba(255, 214, 120, 0.34 * power),
            rgba(255, 200, 87, 0.0),
        );
        for i in 0..8 {
            let dir = Vec2::angled(TAU * i as f32 / 8.0 + self.t * 0.5);
            let beat = 0.03 * (self.t * 6.0 + i as f32 * PI).sin();
            let (near, far) = (0.34 + beat, 0.34 + beat + 0.12 * power);
            round_line(
                self.p,
                c + dir * near * s,
                c + dir * far * s,
                0.035 * s,
                honey().gamma_multiply(power),
            );
        }
    }

    pub(super) fn rings(&self, age: f32) {
        let s = self.s;
        let c = self.at(self.anchors.prop);
        for i in 0..3 {
            let k = age - i as f32 * 0.11;
            if !(0.0..0.6).contains(&k) {
                continue;
            }
            let color = honey().gamma_multiply(1.0 - k / 0.6);
            let r = (0.2 + 0.32 * k) * s;
            for way in [0.0, PI] {
                let arc = (0..=8)
                    .map(|j| c + Vec2::angled(way - 0.55 + 1.1 * j as f32 / 8.0) * r)
                    .collect();
                self.p.add(Shape::line(arc, Stroke::new(0.035 * s, color)));
            }
        }
    }

    pub(super) fn ripples(&self) {
        let s = self.s;
        for &(_, age, at) in &self.anchors.impacts {
            let c = self.at(at);
            for i in 0..2 {
                let k = (age - i as f32 * 0.1) / 0.5;
                if (0.0..1.0).contains(&k) {
                    self.p.circle_stroke(
                        c,
                        (0.06 + 0.3 * k) * s,
                        Stroke::new(0.03 * s * (1.0 - 0.5 * k), pale().gamma_multiply(1.0 - k)),
                    );
                }
            }
        }
    }

    pub(super) fn confetti(&self, age: f32, id: f32) {
        if !(0.0..2.1).contains(&age) {
            return;
        }
        let s = self.s;
        let origin = self.at(self.anchors.prop);
        if age < 0.16 {
            let flash = 1.0 - age / 0.16;
            glow(
                self.p,
                origin,
                0.4 * s,
                rgba(255, 240, 200, flash),
                rgba(255, 200, 87, 0.0),
            );
        }
        let alpha = 1.0 - sstep(1.4, 2.1, age);
        for i in 0..26 {
            let fi = i as f32;
            let (h1, h2, h3) = (
                hash1(fi * 4.7 + id),
                hash1(fi * 8.3 + id * 1.7),
                hash1(fi * 2.9 + id * 3.1),
            );
            let dir = Vec2::angled(-PI / 2.0 - 0.45 + 1.5 * (h1 - 0.5));
            let slow = 1.0 - (-3.4 * age).exp();
            let fall = 0.34 * age * age + 0.05 * (age * 7.0 + fi).sin();
            let at = origin + (dir * (0.25 + 0.62 * h2) * slow + vec2(0.0, fall)) * s;
            let spin = age * (4.0 + 6.0 * h3) + fi;
            let long = Vec2::angled(spin) * 0.055 * s;
            let wide = Vec2::angled(spin + PI / 2.0) * 0.032 * s * (age * 9.0 + fi).cos();
            let color = [honey(), sky(), mint(), ember(), rose()][i % 5].gamma_multiply(alpha);
            self.p.add(Shape::convex_polygon(
                vec![
                    at - long - wide,
                    at + long - wide,
                    at + long + wide,
                    at - long + wide,
                ],
                color,
                Stroke::NONE,
            ));
        }
    }

    pub(super) fn glint(&self, age: f32) {
        let k = age / 0.7;
        if !(0.0..1.0).contains(&k) {
            return;
        }
        let c = self.at(self.anchors.prop);
        let r = 0.2 * self.s * (k * PI).sin();
        glow(
            self.p,
            c,
            r * 0.9,
            rgba(255, 255, 255, 0.5),
            rgba(255, 255, 255, 0.0),
        );
        star4(self.p, c, r, k * 1.6, Color32::WHITE);
    }

    pub(super) fn burst(&self, age: f32) {
        const RAYS: usize = 11;
        let k = age / 0.62;
        if !(0.0..1.0).contains(&k) {
            return;
        }
        let c = self.at(self.anchors.prop);
        let out = 1.0 - (1.0 - k) * (1.0 - k) * (1.0 - k);
        for i in 0..RAYS {
            let dir = Vec2::angled(TAU * (i as f32 + 0.25) / RAYS as f32);
            let far = (0.34 + 0.34 * out) * self.s;
            let near = far - 0.15 * (1.0 - k) * self.s;
            let color = party(i).gamma_multiply((1.6 * (1.0 - k)).min(1.0));
            round_line(self.p, c + dir * near, c + dir * far, 0.042 * self.s, color);
        }
    }

    pub(super) fn toot(&self, age: f32, id: f32) {
        let s = self.s;
        let c = self.at(self.anchors.prop);
        for i in 0..3 {
            let k = (age - 0.09 * i as f32) / 0.8;
            if !(0.0..1.0).contains(&k) {
                continue;
            }
            let lane = [-1.75, -1.2, -0.65][i];
            let wobble = 0.05 * (k * 9.0 + id + i as f32).sin();
            let far = 0.12 + 0.55 * (1.0 - (1.0 - k) * (1.0 - k));
            let at = c + (Vec2::angled(lane) * far + vec2(0.0, wobble - 0.12 * k)) * s;
            let color = party(i + id as usize).gamma_multiply((2.2 * (1.0 - k)).min(1.0));
            note(self.p, at, 0.105 * s, i == 1, color);
        }
    }

    pub(super) fn wind(&self, dir: f32) {
        let s = self.s;
        let c = self.at(self.anchors.head);
        self.risers(5, 0.8, |r| {
            let lane = 0.66 - 0.2 * r.index as f32 + 0.1 * hash1(r.seed);
            let long = 0.18 + 0.16 * hash1(r.seed + 0.4);
            let from = c + vec2(-dir * (0.62 + 0.42 * r.k), lane) * s;
            let to = from - vec2(dir * long, 0.0) * s;
            let color = pale().gamma_multiply(0.6 * bump(r.k, 0.0, 1.0));
            self.p
                .line_segment([from, to], Stroke::new(0.022 * s, color));
        });
    }

    pub(super) fn bubbles(&self) {
        let s = self.s;
        let c = self.at(self.anchors.head);
        self.risers(6, 2.2, |r| {
            let lane = (hash1(r.seed) - 0.5) * 1.7;
            let sway = 0.05 * (self.t * 4.0 + r.seed).sin();
            let at = c + vec2((lane + sway) * s, (0.45 - 1.1 * r.k) * s);
            let size = (0.035 + 0.05 * hash1(r.seed + 0.3)) * s;
            self.p
                .circle_filled(at, size, rgba(170, 215, 250, 0.25 * r.alpha));
            self.p.circle_stroke(
                at,
                size,
                Stroke::new(0.015 * s, rgba(200, 230, 255, r.alpha)),
            );
            self.p.circle_filled(
                at - vec2(0.35, 0.35) * size,
                0.2 * size,
                rgba(255, 255, 255, r.alpha),
            );
        });
    }
}
