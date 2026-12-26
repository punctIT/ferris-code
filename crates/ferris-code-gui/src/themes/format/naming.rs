pub(in crate::themes) fn called(file: &str) -> String {
    let stem = file.rsplit_once('.').map_or(file, |(stem, _)| stem);
    let plain = stem.trim_end_matches(|c: char| !c.is_alphabetic());
    plain.trim().to_lowercase()
}

pub(super) fn title(name: &str, longest: usize) -> Option<String> {
    let words = name.split(|c: char| c.is_whitespace() || "-_.".contains(c));
    let words: Vec<&str> = words.filter(|word| !word.is_empty()).collect();
    let whole = words.join(" ");
    if !whole.contains(char::is_alphabetic) {
        return None;
    }
    let mut letters = whole.chars();
    let first = letters.next().into_iter().flat_map(char::to_uppercase);
    let short: String = first.chain(letters).take(longest).collect();
    Some(short.trim_end().to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_at_the_end_do_not_change_what_a_file_is_for() {
        for (file, name) in [
            ("idle.gif", "idle"),
            ("Idle-2.GIF", "idle"),
            ("idle (3).png", "idle"),
            ("Night Sky.webp", "night sky"),
            ("12.gif", ""),
            ("idle", "idle"),
        ] {
            assert_eq!(called(file), name);
        }
    }

    #[test]
    fn a_title_is_made_of_the_name_of_a_file() {
        for (name, made) in [
            ("night-garden", Some("Night garden")),
            ("My_cat 2", Some("My cat 2")),
            ("ăla mic", Some("Ăla mic")),
            ("200", None),
            ("--", None),
        ] {
            assert_eq!(title(name, 40).as_deref(), made);
        }
        assert_eq!(title("a very long name", 6).as_deref(), Some("A very"));
    }
}
