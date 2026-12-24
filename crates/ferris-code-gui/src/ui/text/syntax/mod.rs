mod coloring;
mod colors;
mod drawing;
mod languages;

use eframe::egui::Color32;

pub use coloring::{install, lines};
pub use drawing::{highlight, line_job};
pub use languages::{language_count, language_name};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Span {
    pub start: u32,
    pub end: u32,
    pub color: Color32,
    pub italic: bool,
}
