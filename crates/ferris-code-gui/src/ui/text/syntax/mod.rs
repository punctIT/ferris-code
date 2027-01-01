mod coloring;
mod drawing;

pub use coloring::{install, lines};
pub use common::client::code::{Span, language_count, language_name};
pub use drawing::{highlight, line_job};
