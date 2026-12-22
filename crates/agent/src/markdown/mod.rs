mod front_matter;

pub use front_matter::FrontMatter;

pub fn shorten(text: &str, most_bytes: usize) -> String {
    if text.len() <= most_bytes {
        return text.to_owned();
    }
    let end = text.floor_char_boundary(most_bytes);
    let end = text[..end].rfind('\n').unwrap_or(end);
    format!(
        "{}\n[The rest was left out to save space]",
        text[..end].trim_end()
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
