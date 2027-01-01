mod cells;
mod shades;
#[cfg(test)]
mod tests;

use appcui::graphics::Color;

pub use shades::{Shade, band, fract, grain, mix, noise, rise, shade, swing};

pub struct Canvas {
    pub width: usize,
    pub height: usize,
    dots: Vec<Option<Color>>,
}

impl Canvas {
    pub fn new(columns: u32, rows: u32) -> Self {
        let (width, height) = (columns as usize, 2 * rows as usize);
        Self {
            width,
            height,
            dots: vec![None; width * height],
        }
    }

    pub fn put(&mut self, x: usize, y: usize, color: Option<Color>) {
        self.dots[y * self.width + x] = color;
    }

    pub fn dot(&mut self, x: f64, y: f64, color: Color) {
        let (x, y) = (x.round(), y.round());
        let inside = |place: f64, end: usize| place >= 0.0 && place < end as f64;
        if inside(x, self.width) && inside(y, self.height) {
            self.put(x as usize, y as usize, Some(color));
        }
    }

    pub fn line(&mut self, from: (f64, f64), to: (f64, f64), color: Color) {
        let (wide, tall) = (to.0 - from.0, to.1 - from.1);
        let steps = (wide.abs().max(tall.abs()) * 1.5).max(1.0) as u32;
        for step in 0..=steps {
            let along = f64::from(step) / f64::from(steps);
            self.dot(from.0 + wide * along, from.1 + tall * along, color);
        }
    }

    pub fn art(&mut self, x: f64, y: f64, art: &[&str], ink: impl Fn(char) -> Option<Color>) {
        let (x, y) = (x.round(), y.round());
        for (row, line) in (0u32..).zip(art) {
            for (column, letter) in (0u32..).zip(line.chars()) {
                if let Some(color) = ink(letter) {
                    self.dot(x + f64::from(column), y + f64::from(row), color);
                }
            }
        }
    }

    pub fn at(&self, x: usize, y: usize) -> Option<Color> {
        self.dots[y * self.width + x]
    }
}
