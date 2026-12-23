use reqwest::header::{HeaderMap, WWW_AUTHENTICATE};

const SCHEME: &str = "bearer";
const TOO_LITTLE: &str = "insufficient_scope";

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Challenge {
    pub metadata: Option<String>,
    pub scope: Option<String>,
    pub too_little: bool,
}

impl Challenge {
    pub fn read(headers: &HeaderMap) -> Self {
        let mut found = Self::default();
        let written = headers.get_all(WWW_AUTHENTICATE).iter();
        for text in written.filter_map(|text| text.to_str().ok()) {
            let mut ours = false;
            for part in parts(text) {
                match part {
                    Part::Scheme(scheme) => ours = scheme.eq_ignore_ascii_case(SCHEME),
                    Part::Value(name, value) if ours => found.learn(&name, value),
                    Part::Value(..) => {}
                }
            }
        }
        found
    }

    fn learn(&mut self, name: &str, value: String) {
        match name.to_ascii_lowercase().as_str() {
            "resource_metadata" => self.metadata = Some(value),
            "scope" => self.scope = Some(value).filter(|scope| !scope.trim().is_empty()),
            "error" => self.too_little = value == TOO_LITTLE,
            _ => {}
        }
    }
}

enum Part {
    Scheme(String),
    Value(String, String),
}

fn parts(text: &str) -> Vec<Part> {
    let mut parts = Vec::new();
    let mut rest = text;
    loop {
        rest = rest.trim_start_matches([' ', '\t', ',']);
        if rest.is_empty() {
            return parts;
        }
        let end = rest.find([' ', '\t', ',', '=']).unwrap_or(rest.len());
        let (word, after) = rest.split_at(end);
        let after = after.trim_start();
        match after.strip_prefix('=') {
            Some(after) => {
                let (value, after) = value(after.trim_start());
                parts.push(Part::Value(word.to_owned(), value));
                rest = after;
            }
            None => {
                parts.push(Part::Scheme(word.to_owned()));
                rest = after;
            }
        }
    }
}

fn value(text: &str) -> (String, &str) {
    let Some(quoted) = text.strip_prefix('"') else {
        let end = text.find([' ', '\t', ',']).unwrap_or(text.len());
        return (text[..end].to_owned(), &text[end..]);
    };
    let mut value = String::new();
    let mut chars = quoted.char_indices();
    while let Some((at, c)) = chars.next() {
        match c {
            '"' => return (value, &quoted[at + 1..]),
            '\\' => value.extend(chars.next().map(|(_, c)| c)),
            c => value.push(c),
        }
    }
    (value, "")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(all: &[&str]) -> Challenge {
        let mut headers = HeaderMap::new();
        for text in all {
            headers.append(WWW_AUTHENTICATE, text.parse().unwrap());
        }
        Challenge::read(&headers)
    }

    #[test]
    fn only_what_is_said_about_bearers_counts() {
        let known = read(&[
            r#"Basic realm="scope=x", Bearer error="insufficient_scope", scope="a b", resource_metadata="https://a.b/\"c\"""#,
        ]);
        assert_eq!(known.metadata.as_deref(), Some("https://a.b/\"c\""));
        assert_eq!(known.scope.as_deref(), Some("a b"));
        assert!(known.too_little);
        let plain = read(&[
            "Digest scope=no",
            "bearer scope=files:read , error=invalid_token",
        ]);
        assert_eq!(plain.scope.as_deref(), Some("files:read"));
        assert!(!plain.too_little && plain.metadata.is_none());
        for strange in ["", "Bearer", "Bearer scope=\"", "=,=", "Bearer scope=\"a\\"] {
            let _ = read(&[strange]);
        }
        assert_eq!(read(&["Bearer scope=\"\""]), Challenge::default());
    }
}
