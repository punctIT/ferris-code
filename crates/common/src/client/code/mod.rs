mod cache;
mod colors;
mod languages;
mod painter;
#[cfg(test)]
mod tests;
mod worker;

use std::hash::{DefaultHasher, Hash, Hasher};
use std::sync::Arc;

pub use colors::{CodeColors, Rgb};
pub use languages::{language_count, language_name};
pub use worker::install;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Span {
    pub start: u32,
    pub end: u32,
    pub color: Rgb,
    pub italic: bool,
}

pub type Lines = Arc<Vec<Arc<[Span]>>>;

struct Order {
    key: u64,
    lang: String,
    colors: CodeColors,
    text: String,
}

impl Order {
    fn new<'a>(
        key: u64,
        lang: &str,
        lines: impl Iterator<Item = &'a str>,
        colors: &CodeColors,
    ) -> Self {
        let mut text = String::new();
        for (i, line) in lines.enumerate() {
            if i > 0 {
                text.push('\n');
            }
            text.push_str(line);
        }
        Self {
            key,
            lang: lang.to_owned(),
            colors: *colors,
            text,
        }
    }
}

pub fn lines<'a, I>(lang: &str, lines: I, colors: &CodeColors) -> Lines
where
    I: IntoIterator<Item = &'a str> + Clone,
{
    let key = key_of(lang, lines.clone().into_iter(), colors);
    if let Some(known) = cache::lock().get(key) {
        return known;
    }
    worker::color(key, || Order::new(key, lang, lines.into_iter(), colors))
}

fn key_of<'a>(lang: &str, lines: impl Iterator<Item = &'a str>, colors: &CodeColors) -> u64 {
    let mut hasher = DefaultHasher::new();
    lang.hash(&mut hasher);
    colors.hash(&mut hasher);
    for line in lines {
        line.hash(&mut hasher);
    }
    hasher.finish()
}
