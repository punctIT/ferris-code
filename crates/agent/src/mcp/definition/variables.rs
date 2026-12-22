use std::env;

pub fn fill(text: &str) -> String {
    fill_with(text, |name| env::var(name).ok())
}

fn fill_with(text: &str, value: impl Fn(&str) -> Option<String>) -> String {
    let mut filled = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(start) = rest.find("${") {
        let Some(length) = rest[start..].find('}') else {
            break;
        };
        let (before, end) = (&rest[..start], start + length + 1);
        let asked = &rest[start + 2..end - 1];
        let (name, usual) = match asked.split_once(":-") {
            Some((name, usual)) => (name, Some(usual)),
            None => (asked, None),
        };
        filled += before;
        match value(name).or_else(|| usual.map(str::to_owned)) {
            Some(value) => filled += &value,
            None => filled += &rest[start..end],
        }
        rest = &rest[end..];
    }
    filled + rest
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn variables_are_filled_in() {
        let value = |name: &str| match name {
            "HOST" => Some("example.com".to_owned()),
            "EMPTY" => Some(String::new()),
            _ => None,
        };
        let fill = |text| fill_with(text, value);
        assert_eq!(fill("https://${HOST}/mcp"), "https://example.com/mcp");
        assert_eq!(fill("${PORT:-80}${EMPTY:-x}|${HOST}"), "80|example.com");
        assert_eq!(fill("${GONE} $HOST ${HOST"), "${GONE} $HOST ${HOST");
    }
}
