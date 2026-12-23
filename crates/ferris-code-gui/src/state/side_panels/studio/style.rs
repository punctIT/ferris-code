use std::ops::Range;

pub fn with(tag: &str, name: &str, value: &str) -> (String, String) {
    let known = attribute(tag);
    let before = known.as_ref().map_or("", |(_, value)| &tag[value.clone()]);
    let style = restyled(&decoded(before), name, value);
    let written = format!(
        " style=\"{}\"",
        style.replace('&', "&amp;").replace('"', "&quot;")
    );
    let new = match known {
        Some((whole, _)) => format!("{}{written}{}", &tag[..whole.start], &tag[whole.end..]),
        None => {
            let end = tag.len() - if tag.ends_with("/>") { 2 } else { 1 };
            format!("{}{written}{}", tag[..end].trim_end(), &tag[end..])
        }
    };
    (new, style)
}

fn decoded(text: &str) -> String {
    let text = text.replace("&quot;", "\"").replace("&#39;", "'");
    text.replace("&amp;", "&")
}

fn restyled(style: &str, name: &str, value: &str) -> String {
    let mut rules: Vec<String> = Vec::new();
    for rule in rules_of(style) {
        let known = rule.split_once(':').map_or(rule, |(known, _)| known);
        let known = known.trim().to_ascii_lowercase();
        let has_parts = matches!(name, "background" | "padding");
        let covered = known
            .strip_prefix(name)
            .is_some_and(|rest| rest.is_empty() || (has_parts && rest.starts_with('-')));
        if !covered {
            rules.push(rule.trim().to_owned());
        }
    }
    rules.push(format!("{name}: {value}"));
    rules.join("; ")
}

fn rules_of(style: &str) -> Vec<&str> {
    let mut rules = Vec::new();
    let (mut from, mut depth, mut quote) = (0, 0_usize, None);
    for (at, c) in style.char_indices() {
        match (quote, c) {
            (Some(mark), _) if c == mark => quote = None,
            (Some(_), _) => {}
            (None, '"' | '\'') => quote = Some(c),
            (None, '(') => depth += 1,
            (None, ')') => depth = depth.saturating_sub(1),
            (None, ';') if depth == 0 => {
                rules.push(&style[from..at]);
                from = at + 1;
            }
            _ => {}
        }
    }
    rules.push(&style[from..]);
    rules.retain(|rule| !rule.trim().is_empty());
    rules
}

fn attribute(tag: &str) -> Option<(Range<usize>, Range<usize>)> {
    let bytes = tag.as_bytes();
    let blank = |at: usize| bytes.get(at).is_some_and(u8::is_ascii_whitespace);
    let ends = |at: usize| bytes.get(at).is_none_or(|byte| matches!(byte, b'>' | b'/'));
    let mut at = tag.find(|c: char| c.is_ascii_whitespace())?;
    loop {
        let start = at;
        while blank(at) || bytes.get(at) == Some(&b'/') {
            at += 1;
        }
        if ends(at) {
            return None;
        }
        let name = at;
        while !blank(at) && !ends(at) && bytes[at] != b'=' {
            at += 1;
        }
        let name = &tag[name..at];
        let mut value = at..at;
        let mut next = at;
        while blank(next) {
            next += 1;
        }
        if bytes.get(next) == Some(&b'=') {
            at = next + 1;
            while blank(at) {
                at += 1;
            }
            match bytes.get(at) {
                Some(&mark @ (b'"' | b'\'')) => {
                    let inside = &bytes[at + 1..];
                    let length = inside.iter().position(|byte| *byte == mark)?;
                    value = at + 1..at + 1 + length;
                    at = value.end + 1;
                }
                _ => {
                    let from = at;
                    while !blank(at) && bytes.get(at).is_some_and(|byte| *byte != b'>') {
                        at += 1;
                    }
                    value = from..at;
                }
            }
        } else if name.is_empty() {
            at += 1;
        }
        if name.eq_ignore_ascii_case("style") {
            return Some((start..at, value));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_rule_is_added_or_replaced() {
        let tag = |tag: &str| with(tag, "color", "#ffffff").0;
        assert_eq!(tag("<p>"), "<p style=\"color: #ffffff\">");
        assert_eq!(
            tag("<img src=a.b />"),
            "<img src=a.b style=\"color: #ffffff\"/>"
        );
        assert_eq!(
            tag("<p class='a' style='margin: 0; COLOR:red;' id=b>"),
            "<p class='a' style=\"margin: 0; color: #ffffff\" id=b>"
        );
        assert_eq!(
            tag("<p data-style=\"x\" style=\"background: url('a;b')\">"),
            "<p data-style=\"x\" style=\"background: url('a;b'); color: #ffffff\">"
        );
        assert_eq!(
            tag("<p hidden style=color:red>"),
            "<p hidden style=\"color: #ffffff\">"
        );
        assert_eq!(tag("<p style>"), "<p style=\"color: #ffffff\">");
    }

    #[test]
    fn longer_rules_of_the_same_kind_give_way() {
        let tag = "<p style=\"background-color: red; background-image: none; padding-top: 2px\">";
        let (new, style) = with(tag, "background", "#000000");
        assert_eq!(style, "padding-top: 2px; background: #000000");
        assert!(new.contains(&style));
    }

    #[test]
    fn quotes_never_end_the_attribute() {
        let (new, _) = with("<p style=\"font-family: &quot;A B&quot;\">", "color", "red");
        assert_eq!(
            new,
            "<p style=\"font-family: &quot;A B&quot;; color: red\">"
        );
    }
}
