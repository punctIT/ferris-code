use appcui::graphics::Color;

use crate::ferris::AN_ACT;
use crate::ferris::body::{self, Eyes, Pose, ink};
use crate::pixels::{Canvas, fract, rise};

const SETTLES: f64 = 0.8;
const A_BLINK: f64 = 0.16;
const BLINKS: f64 = 3.7;

pub struct Show<'a> {
    pub canvas: &'a mut Canvas,
    pub x: f64,
    pub ground: f64,
    pub room: f64,
    pub time: f64,
}

impl Show<'_> {
    pub fn part(&self) -> f64 {
        rise(0.0, SETTLES, self.time) * rise(AN_ACT, AN_ACT - SETTLES, self.time)
    }

    pub fn crab(&mut self, mut pose: Pose) {
        if pose.eyes == Eyes::Open && fract(self.time / BLINKS + 0.4) * BLINKS < A_BLINK {
            pose.eyes = Eyes::Shut;
        }
        body::draw(self.canvas, (self.x, self.ground), &pose);
    }

    pub fn dot(&mut self, x: f64, y: f64, color: Color) {
        self.canvas.dot(self.x + x, self.ground + y, color);
    }

    pub fn blob(&mut self, x: f64, y: f64, color: Color) {
        self.painted(x, y, &["oo", "oo"], |_| Some(color));
    }

    pub fn line(&mut self, from: (f64, f64), to: (f64, f64), color: Color) {
        let at = |(x, y): (f64, f64)| (self.x + x, self.ground + y);
        self.canvas.line(at(from), at(to), color);
    }

    pub fn art(&mut self, x: f64, y: f64, art: &[&str]) {
        self.painted(x, y, art, ink);
    }

    pub fn painted(&mut self, x: f64, y: f64, art: &[&str], ink: impl Fn(char) -> Option<Color>) {
        self.canvas.art(self.x + x, self.ground + y, art, ink);
    }
}
