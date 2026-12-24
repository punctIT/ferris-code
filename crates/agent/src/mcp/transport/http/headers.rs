use std::collections::BTreeMap;

use base64::Engine;
use base64::prelude::BASE64_STANDARD;
use reqwest::header::{HeaderMap, HeaderName, HeaderValue};

use crate::mcp::transport::Problem;
use crate::provider::Key;

const BEFORE: &str = "=?base64?";
const AFTER: &str = "?=";

pub fn of(written: &BTreeMap<String, Key>) -> Result<HeaderMap, Problem> {
    let mut headers = HeaderMap::with_capacity(written.len());
    for (name, value) in written {
        let wrong = || Problem::Other(format!("The header {name} can't be sent."));
        let known: HeaderName = name.parse().map_err(|_| wrong())?;
        let mut value = HeaderValue::from_str(value.reveal()).map_err(|_| wrong())?;
        value.set_sensitive(true);
        headers.insert(known, value);
    }
    Ok(headers)
}

pub fn encoded(value: &str) -> String {
    let visible = |c: char| c == '\t' || (' '..='~').contains(&c);
    let looks_encoded = value.starts_with(BEFORE) && value.ends_with(AFTER);
    if value.chars().all(visible) && value.trim() == value && !looks_encoded {
        value.to_owned()
    } else {
        format!("{BEFORE}{}{AFTER}", BASE64_STANDARD.encode(value))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_value_that_is_not_plain_is_wrapped() {
        assert_eq!(encoded("us-west 1"), "us-west 1");
        assert_eq!(encoded("măi"), "=?base64?bcSDaQ==?=");
        assert_eq!(encoded(" a"), "=?base64?IGE=?=");
        assert_eq!(encoded("a\nb"), "=?base64?YQpi?=");
        let twice = encoded("=?base64?YQ==?=");
        assert!(twice.starts_with("=?base64?PT9") && twice != "=?base64?YQ==?=");
    }

    #[test]
    fn a_header_never_shows_its_value() {
        let written = BTreeMap::from([("Authorization".to_owned(), Key::new("Bearer hunter2"))]);
        let headers = of(&written).unwrap();
        assert_eq!(headers["authorization"], "Bearer hunter2");
        assert!(!format!("{headers:?}").contains("hunter2"));
        let wrong = BTreeMap::from([("Bad name".to_owned(), Key::new("a"))]);
        assert!(of(&wrong).unwrap_err().to_string().contains("Bad name"));
    }
}
