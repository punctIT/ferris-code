use eframe::egui::{ColorImage, Vec2};

use crate::platform::pdf::Trouble;

pub struct Paper;

impl Paper {
    pub fn open(_: &[u8]) -> Result<Self, Trouble> {
        Err(Trouble::NoEngine)
    }

    pub fn sizes(&self) -> Vec<Vec2> {
        Vec::new()
    }

    pub fn draw(&self, _: usize, _: u32) -> Option<ColorImage> {
        None
    }
}
