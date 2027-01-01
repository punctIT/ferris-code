pub const STUDIO: &str = "/studio ";

pub fn title_from(text: &str) -> String {
    const MAX: usize = 48;
    let text = text.strip_prefix(STUDIO).unwrap_or(text);
    let line = text.lines().next().unwrap_or("A picture");
    let line = line.replace(['`', '*', '#'], "");
    let line = line.trim();
    if line.chars().count() <= MAX {
        return line.to_owned();
    }
    let mut cut: String = line.chars().take(MAX).collect();
    if let Some(space) = cut.rfind(' ').filter(|&i| i > MAX / 2) {
        cut.truncate(space);
    }
    let end = |c: char| c.is_whitespace() || c.is_ascii_punctuation();
    format!("{}…", cut.trim_end_matches(end))
}

#[cfg(test)]
mod tests {
    use super::title_from;

    #[test]
    fn titles_are_short() {
        assert_eq!(title_from("Fix the bug\nmore details"), "Fix the bug");
        assert_eq!(title_from(""), "A picture");
        assert_eq!(title_from("/studio a sign-in page"), "a sign-in page");
        assert_eq!(title_from("Explain `Vec` **now**."), "Explain Vec now.");
        let long = "Write a streaming client for the Gemini API with retries and backoff please";
        let t = title_from(long);
        assert!(t.ends_with('…'));
        assert!(t.chars().count() <= 49);
    }
}
