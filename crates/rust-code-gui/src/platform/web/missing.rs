use eframe::wgpu::rwh::HasWindowHandle;

use crate::platform::web::{Move, News, Place, Start};

pub struct Browser;

impl Browser {
    pub fn start(_: &impl HasWindowHandle, _: Start<'_>) -> Option<Self> {
        None
    }

    pub fn news(&self) -> Vec<News> {
        Vec::new()
    }

    pub fn open(&self, _: &str) {}

    pub fn make(&self, _: Move) {}

    pub fn show(&mut self, _: Place) {}

    pub fn hide(&mut self) {}

    pub fn save_memory(&self) {}

    pub fn stand_still(&self) {}

    pub fn is_heard(&self) -> bool {
        false
    }

    pub fn follow_theme(&mut self, _: bool) {}

    pub fn window_moved(&self) {}

    pub fn has_focus(&self) -> bool {
        false
    }

    pub fn give_focus_back(&self) {}
}
