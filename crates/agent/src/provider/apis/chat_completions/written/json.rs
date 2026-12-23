use std::fmt::Write as _;

pub(super) fn length(text: &str) -> Option<usize> {
    let mut depth = 0_usize;
    let mut quoted = false;
    let mut escaped = false;
    for (at, byte) in text.bytes().enumerate() {
        match byte {
            _ if escaped => escaped = false,
            b'\\' if quoted => escaped = true,
            b'"' => quoted = !quoted,
            b'{' | b'[' if !quoted => depth += 1,
            b'}' | b']' if !quoted => {
                depth = depth.saturating_sub(1);
                if depth == 0 {
                    return Some(at + 1);
                }
            }
            _ => {}
        }
    }
    None
}

pub(super) fn tidied(text: &str) -> String {
    let mut tidy = String::with_capacity(text.len() + 16);
    let mut quoted = false;
    let mut letters = text.chars();
    while let Some(letter) = letters.next() {
        match letter {
            '"' => {
                quoted = !quoted;
                tidy.push('"');
            }
            '\\' if quoted => match letters.next() {
                Some('\'') => tidy.push('\''),
                Some(next) => {
                    let known = r#""\/bfnrtu"#.contains(next);
                    tidy.push_str(if known { "\\" } else { "\\\\" });
                    tidy.push(next);
                }
                None => tidy.push('\\'),
            },
            '\n' if quoted => tidy.push_str("\\n"),
            '\r' if quoted => tidy.push_str("\\r"),
            '\t' if quoted => tidy.push_str("\\t"),
            letter if quoted && letter.is_control() => {
                let _ = write!(tidy, "\\u{:04x}", u32::from(letter));
            }
            letter => tidy.push(letter),
        }
    }
    tidy
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_end_is_found_behind_brackets_in_quotes() {
        let object = r#"{"a":"} \" ]","b":[1,{"c":"\\"}]}"#;
        assert_eq!(length(&format!("{object} and more }}")), Some(object.len()));
        assert_eq!(length(&object[..object.len() - 1]), None);
        assert_eq!(length(r#"{"a":"}"#), None);
    }

    #[test]
    fn small_slips_are_put_right() {
        let slips = "{\"a\": \"one\n\ttwo\", \"b\": \"it\\'s \\d\", \"c\": \"\\n\\\"\"}";
        let value: serde_json::Value = serde_json::from_str(&tidied(slips)).unwrap();
        assert_eq!(value["a"], "one\n\ttwo");
        assert_eq!(value["b"], "it's \\d");
        assert_eq!(value["c"], "\n\"");
    }
}
