pub mod changes;
pub mod help;
pub mod prompts;
pub mod running;
pub mod team;
pub mod usage;

use crate::look::{bold, colors, ink};
use crate::text::Row;

pub fn heading(text: impl Into<String>) -> Row {
    Row::of(text, bold(colors().accent_text))
}

pub fn none(text: &str) -> Row {
    Row::of(text, ink(colors().muted))
}
