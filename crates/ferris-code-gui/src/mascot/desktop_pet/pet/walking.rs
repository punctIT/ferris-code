use eframe::egui::Vec2;

use crate::mascot;
use crate::mascot::desktop_pet::pet::{Mode, Pet};

const WALK_SPEED: f32 = 50.0;
const GRAVITY: f32 = 2600.0;

impl Pet {
    pub(super) fn rand(&mut self) -> f32 {
        let mut x = self.seed;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.seed = x;
        (x >> 8) as f32 / (1u32 << 24) as f32
    }

    pub(super) fn next(&mut self, now: f64, min_x: f32, max_x: f32) {
        let r = self.rand();
        let len = self.rand();
        if r < 0.42 {
            let near_left = self.pos.x < min_x + (max_x - min_x) * 0.15;
            let near_right = self.pos.x > max_x - (max_x - min_x) * 0.15;
            self.right = if near_left {
                true
            } else if near_right {
                false
            } else {
                self.rand() < 0.5
            };
            self.set(Mode::Walk, now, 6.0 + 5.0 * len);
        } else if r < 0.68 {
            self.set(Mode::Rest, now, 11.0 + 5.0 * len);
        } else if r < 0.84 {
            self.set(Mode::Tinker, now, 11.0 + 5.0 * len);
        } else if r < 0.92 || !self.naps {
            self.set(Mode::Party, now, mascot::CELEBRATION);
        } else {
            self.set(Mode::Nap, now, 14.0 + 8.0 * len);
        }
    }

    pub(super) fn step(
        &mut self,
        dt: f32,
        now: f64,
        ppp: f32,
        ground: f32,
        min_x: f32,
        max_x: f32,
    ) {
        match self.mode {
            Mode::Held => return,
            Mode::Fall => {
                self.vel.y += GRAVITY * ppp * dt;
                self.vel.x *= 1.0 - (1.2 * dt).min(1.0);
                self.pos += self.vel * dt;
                if self.pos.x < min_x || self.pos.x > max_x {
                    self.pos.x = self.pos.x.clamp(min_x, max_x);
                    self.vel.x = -self.vel.x * 0.5;
                }
                if self.pos.y >= ground {
                    self.pos.y = ground;
                    self.vel = Vec2::ZERO;
                    self.set(Mode::Party, now, mascot::CELEBRATION);
                }
                return;
            }
            Mode::Walk if !self.hover && !self.still => {
                let dir = if self.right { 1.0 } else { -1.0 };
                self.pos.x += dir * WALK_SPEED * ppp * dt;
                if self.pos.x <= min_x {
                    self.right = true;
                } else if self.pos.x >= max_x {
                    self.right = false;
                }
            }
            _ => {}
        }
        self.pos.x = self.pos.x.clamp(min_x, max_x);
        self.pos.y = ground;
        if now >= self.until && !self.hover {
            self.next(now, min_x, max_x);
        }
    }
}
