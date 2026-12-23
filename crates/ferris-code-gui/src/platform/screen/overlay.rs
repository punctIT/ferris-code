use eframe::egui::Pos2;

use crate::platform::screen::imp;

#[derive(Clone, Copy, Debug, Default)]
pub struct Overlay {
    pub(super) window: usize,
    pub(super) shape: (i32, i32, i32),
    pub(super) fresh: u8,
    pub(super) tick: u8,
    pub(super) through: bool,
}

impl Overlay {
    pub fn keep(&mut self, title: &str) {
        imp::keep_overlay(self, title);
    }

    pub fn move_to(&self, px: Pos2) -> bool {
        imp::move_overlay(self, px)
    }

    pub fn is_on_top_at(&self, px: Pos2) -> bool {
        imp::is_on_top_at(self, px)
    }

    pub fn click_through(&mut self, on: bool) -> bool {
        self.through = on;
        imp::apply_click_through(self)
    }
}
