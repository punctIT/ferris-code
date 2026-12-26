mod cache;
mod painter;
mod worker;

#[cfg(test)]
mod tests;

use std::hash::{DefaultHasher, Hash, Hasher};
use std::sync::Arc;

use crate::ui::text::syntax::Span;
use crate::ui::theme::{self, Palette};

pub use worker::install;

pub type Lines = Arc<Vec<Arc<[Span]>>>;

struct Order {
    key: u64,
    lang: String,
    look: u64,
    palette: Palette,
    text: String,
}

impl Order {
    fn new<'a>(key: u64, lang: &str, lines: impl Iterator<Item = &'a str>) -> Self {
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
            look: theme::chosen_id(),
            palette: theme::chosen(),
            text,
        }
    }
}

pub fn lines<'a, I>(lang: &str, lines: I) -> Lines
where
    I: IntoIterator<Item = &'a str> + Clone,
{
    let key = key_of(lang, lines.clone().into_iter());
    if let Some(known) = cache::lock().get(key) {
        return known;
    }
    worker::color(key, || Order::new(key, lang, lines.into_iter()))
}

fn key_of<'a>(lang: &str, lines: impl Iterator<Item = &'a str>) -> u64 {
    let mut hasher = DefaultHasher::new();
    lang.hash(&mut hasher);
    theme::chosen_id().hash(&mut hasher);
    for line in lines {
        line.hash(&mut hasher);
    }
    hasher.finish()
}
