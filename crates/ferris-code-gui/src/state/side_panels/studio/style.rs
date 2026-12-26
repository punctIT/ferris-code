use std::ops::Range;

use crate::state::side_panels::studio::stage::Rules;

const WITH_PARTS: [&str; 2] = ["background", "padding"];

pub fn with(tag: &str, rules: &Rules) -> String {
    let known = attribute(tag);
    let before = known.as_ref().map_or("", |(_, value)| &tag[value.clone()]);
    let style = restyled(&decoded(before), rules);
    let written = if style.is_empty() {
        style
    } else {
        let style = style.replace('&', "&amp;").replace('"', "&quot;");
        format!(" style=\"{style}\"")
    };
    match known {
        Some((whole, _)) => format!("{}{written}{}", &tag[..whole.start], &tag[whole.end..]),
        None => {
            let end = tag.len() - if tag.ends_with("/>") { 2 } else { 1 };
            format!("{}{written}{}", tag[..end].trim_end(), &tag[end..])
        }
    }
}

fn decoded(text: &str) -> String {
    let text = text.replace("&quot;", "\"").replace("&#39;", "'");
    text.replace("&amp;", "&")
}

fn covers(new: &str, known: &str) -> bool {
    known
        .strip_prefix(new)
        .is_some_and(|rest| rest.is_empty() || (WITH_PARTS.contains(&new) && rest.starts_with('-')))
}

fn restyled(style: &str, new: &Rules) -> String {
    let stays = |rule: &&str| {
        let known = rule.split_once(':').map_or(*rule, |(known, _)| known);
        let known = known.trim().to_ascii_lowercase();
        !new.iter().any(|(name, _)| covers(name, &known))
    };
    let kept = rules_of(style).into_iter().filter(stays);
    let mut rules: Vec<String> = kept.map(|rule| rule.trim().to_owned()).collect();
    let set = new.iter().filter(|(_, value)| !value.is_empty());
    rules.extend(set.map(|(name, value)| format!("{name}: {value}")));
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

    fn with_rules(tag: &str, rules: &[(&str, &str)]) -> String {
        let rules = rules
            .iter()
            .map(|(name, value)| ((*name).into(), (*value).into()));
        with(tag, &rules.collect())
    }

    #[test]
    fn a_rule_is_added_or_replaced() {
        let tag = |tag: &str| with_rules(tag, &[("color", "#ffffff")]);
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
        assert_eq!(
            with_rules(tag, &[("background", "#000000")]),
            "<p style=\"padding-top: 2px; background: #000000\">"
        );
    }

    #[test]
    fn rules_are_set_together_and_taken_away() {
        let tag = "<p style=\"width: 10px; min-width: 4px; translate: 1px 2px\">";
        assert_eq!(
            with_rules(tag, &[("width", "20px"), ("translate", "")]),
            "<p style=\"min-width: 4px; width: 20px\">"
        );
        let only = "<p style=\"translate: 1px 2px\" id=a>";
        assert_eq!(with_rules(only, &[("translate", "")]), "<p id=a>");
        assert_eq!(with_rules("<p>", &[("translate", "")]), "<p>");
    }

    #[test]
    fn quotes_never_end_the_attribute() {
        let tag = "<p style=\"font-family: &quot;A B&quot;\">";
        assert_eq!(
            with_rules(tag, &[("color", "red")]),
            "<p style=\"font-family: &quot;A B&quot;; color: red\">"
        );
    }
}
