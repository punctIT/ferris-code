use std::sync::LazyLock;

use regex::{Captures, Regex};

static PLACES: LazyLock<Regex> = LazyLock::new(|| {
    let places = r"(\\*)\$(?:ARGUMENTS\[(\d+)\]|(ARGUMENTS)\b|(\d+)|\{(CLAUDE_SKILL_DIR)\}|([A-Za-z_][\w-]*))";
    Regex::new(places).expect("a valid pattern")
});

pub fn fill(body: &str, given: &str, names: &[String], folder: Option<&str>) -> String {
    let given = given.trim();
    let words = words(given);
    let mut used = false;
    let filled = PLACES.replace_all(body, |found: &Captures<'_>| {
        let slashes = &found[1];
        let place = &found[0][slashes.len()..];
        let index = found.get(2).or(found.get(4));
        let mut argument = true;
        let value = if found.get(3).is_some() {
            Some(given)
        } else if let Some(index) = index {
            let index: Option<usize> = index.as_str().parse().ok();
            index.and_then(|i| words.get(i)).map(String::as_str)
        } else if let Some(name) = found.get(6) {
            let index = names.iter().position(|known| known == name.as_str());
            index.map(|i| words.get(i).map_or("", String::as_str))
        } else {
            argument = false;
            folder
        };
        match value {
            None => found[0].to_owned(),
            Some(_) if slashes.len() == 1 => place.to_owned(),
            Some(value) => {
                used |= argument && !value.is_empty();
                format!("{slashes}{value}")
            }
        }
    });
    if used || given.is_empty() {
        filled.into_owned()
    } else {
        format!("{}\n\nARGUMENTS: {given}", filled.trim_end())
    }
}

fn words(text: &str) -> Vec<String> {
    let mut words = Vec::new();
    let mut word: Option<String> = None;
    let mut quote = None;
    for c in text.chars() {
        match quote {
            Some(mark) if c == mark => quote = None,
            Some(_) => word.get_or_insert_default().push(c),
            None if c == '"' || c == '\'' && word.is_none() => {
                quote = Some(c);
                word.get_or_insert_default();
            }
            None if c.is_whitespace() => words.extend(word.take()),
            None => word.get_or_insert_default().push(c),
        }
    }
    words.extend(word);
    words
}

#[cfg(test)]
mod tests {
    use super::*;

    fn filled(body: &str, given: &str) -> String {
        let names = ["issue".to_owned(), "branch".to_owned()];
        fill(body, given, &names, Some("/skills/fix"))
    }

    #[test]
    fn arguments_go_where_the_skill_wants_them() {
        let given = "\"hello world\" main";
        assert_eq!(filled("Fix $ARGUMENTS.", given), format!("Fix {given}."));
        assert_eq!(filled("$0 on $1", given), "hello world on main");
        assert_eq!(filled("$ARGUMENTS[1]!", given), "main!");
        assert_eq!(filled("$issue on $branch", given), "hello world on main");
        assert_eq!(filled("$0 $2", given), "hello world $2");
        assert_eq!(filled("<$branch>$0", "one"), "<>one");
        assert_eq!(
            filled("see ${CLAUDE_SKILL_DIR}/a.md", ""),
            "see /skills/fix/a.md"
        );
    }

    #[test]
    fn what_has_no_place_comes_at_the_end() {
        assert_eq!(filled("Fix it.\n", "12"), "Fix it.\n\nARGUMENTS: 12");
        assert_eq!(filled("Fix $other.", "12"), "Fix $other.\n\nARGUMENTS: 12");
        assert_eq!(filled("Fix it.", " "), "Fix it.");
    }

    #[test]
    fn a_backslash_keeps_the_sign_and_values_are_not_read_again() {
        assert_eq!(filled(r"costs \$1.00 for $0", "a b"), "costs $1.00 for a");
        assert_eq!(filled("$0", "'$1' x"), "$1");
        assert_eq!(words("it's a \"\" b"), ["it's", "a", "", "b"]);
    }
}
