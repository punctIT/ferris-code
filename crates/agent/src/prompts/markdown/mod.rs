mod catalog;
mod front_matter;
mod gist;
mod shelf;

pub use catalog::catalog;
pub use front_matter::FrontMatter;
pub use gist::gist;
pub use shelf::{Shelf, read};

use common::in_a_name;

const LONGEST_NAME: usize = 64;

pub fn is_name(name: &str) -> bool {
    !name.is_empty() && name.chars().count() <= LONGEST_NAME && name.chars().all(in_a_name)
}

pub fn first_bytes(text: &str, most_bytes: usize) -> &str {
    &text[..text.floor_char_boundary(most_bytes)]
}

pub fn shorten(text: &str, most_bytes: usize) -> String {
    if text.len() <= most_bytes {
        return text.to_owned();
    }
    let start = first_bytes(text, most_bytes);
    let start = start.rfind('\n').map_or(start, |end| &start[..end]);
    format!(
        "{}\n[The rest was left out to save space]",
        start.trim_end()
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn long_text_is_shortened_at_a_line() {
        let text = "ășă one line\n".repeat(400);
        let short = shorten(&text, 1000);
        assert!(short.len() < 1100);
        assert!(short.contains("one line\n[The rest was left out"));
        assert_eq!(shorten("short", 1000), "short");
    }
}
