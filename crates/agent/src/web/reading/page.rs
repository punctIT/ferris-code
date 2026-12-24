use common::PageSeen;

use crate::web::Address;
use crate::web::reading::html;
use crate::web::reading::html::characters::{from_old, is_unseen};

const LONGEST_LINE: usize = 800;
const PLAIN: [&str; 6] = ["json", "xml", "javascript", "yaml", "toml", "x-sh"];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Page {
    pub address: Address,
    pub title: Option<String>,
    pub lines: Vec<String>,
    pub cut: bool,
}

impl Page {
    pub fn seen(seen: &PageSeen) -> Result<Self, String> {
        Ok(Self {
            address: Address::read(&seen.address)?,
            title: Some(seen.title.clone()).filter(|title| !title.trim().is_empty()),
            lines: lines(&seen.text),
            cut: false,
        })
    }

    pub(super) fn check(kind: &str) -> Result<(), String> {
        let kind = name(kind);
        let end = kind.rsplit(['/', '+']).next().unwrap_or_default();
        if kind.is_empty() || kind.starts_with("text/") || is_html(&kind) || PLAIN.contains(&end) {
            Ok(())
        } else {
            Err(format!("This is {kind}, not a page with text."))
        }
    }

    pub(super) fn new(
        address: Address,
        kind: &str,
        bytes: &[u8],
        cut: bool,
    ) -> Result<Self, String> {
        let is_page = is_html(&name(kind)) || (name(kind).is_empty() && looks_like_html(bytes));
        if bytes.contains(&0) {
            return Err("This is not a page with text.".into());
        }
        let written_in = parameter(kind, "charset");
        let written_in = written_in.or_else(|| is_page.then(|| declared(bytes)).flatten());
        let text = decoded(bytes, written_in.as_deref());
        let (title, text) = if is_page {
            let read = html::read(&text, address.url());
            (read.title, read.text)
        } else {
            (None, text)
        };
        Ok(Self {
            address,
            title,
            lines: lines(&text),
            cut,
        })
    }
}

fn name(kind: &str) -> String {
    let name = kind.split(';').next().unwrap_or_default();
    name.trim().to_lowercase()
}

fn is_html(name: &str) -> bool {
    matches!(name, "text/html" | "application/xhtml+xml")
}

fn looks_like_html(bytes: &[u8]) -> bool {
    let start = String::from_utf8_lossy(&bytes[..bytes.len().min(1024)]).to_lowercase();
    start.trim_start().starts_with("<!doctype html") || start.contains("<html")
}

fn parameter(kind: &str, wanted: &str) -> Option<String> {
    let mut parameters = kind.split(';').skip(1);
    parameters.find_map(|parameter| {
        let (name, value) = parameter.split_once('=')?;
        let value = value.trim().trim_matches(['"', '\'']);
        (name.trim().eq_ignore_ascii_case(wanted)).then(|| value.to_lowercase())
    })
}

fn declared(bytes: &[u8]) -> Option<String> {
    let start = String::from_utf8_lossy(&bytes[..bytes.len().min(2048)]).to_lowercase();
    let after = start
        .split_once("charset=")?
        .1
        .trim_start_matches(['"', '\'']);
    let end = after.find(|c: char| !c.is_ascii_alphanumeric() && !"-_".contains(c));
    Some(after[..end.unwrap_or(after.len())].to_owned())
}

fn decoded(bytes: &[u8], written_in: Option<&str>) -> String {
    match written_in {
        Some("iso-8859-1" | "latin1" | "windows-1252" | "cp1252") => {
            bytes.iter().map(|byte| from_old(*byte)).collect()
        }
        _ => String::from_utf8_lossy(bytes).into_owned(),
    }
}

fn lines(text: &str) -> Vec<String> {
    let mut lines = Vec::new();
    for line in text.split('\n') {
        let line: String = line.chars().filter(|c| !is_unseen(*c)).collect();
        let mut rest = line.trim_end();
        while rest.len() > LONGEST_LINE {
            let most = (0..=LONGEST_LINE).rev().find(|i| rest.is_char_boundary(*i));
            let most = most.unwrap_or(rest.len());
            let end = rest[..most]
                .rfind(' ')
                .filter(|end| *end > 0)
                .unwrap_or(most);
            lines.push(rest[..end].to_owned());
            rest = rest[end..].trim_start();
        }
        let twice = rest.is_empty() && lines.last().is_none_or(String::is_empty);
        if !twice {
            lines.push(rest.to_owned());
        }
    }
    while lines.last().is_some_and(String::is_empty) {
        lines.pop();
    }
    lines
}

#[cfg(test)]
mod tests {
    use super::*;

    fn page(kind: &str, bytes: &[u8]) -> Result<Page, String> {
        Page::check(kind)?;
        Page::new(Address::read("example.com").unwrap(), kind, bytes, false)
    }

    #[test]
    fn a_page_is_read_by_its_kind() {
        let html = b"<!DOCTYPE html><title>Hi</title><p>One &amp; two";
        for kind in ["text/html; charset=utf-8", "Application/XHTML+XML", ""] {
            let page = page(kind, html).unwrap();
            assert_eq!(page.title.as_deref(), Some("Hi"));
            assert_eq!(page.lines, ["One & two"]);
        }
        let plain = page("text/plain", html).unwrap();
        assert!(plain.title.is_none() && plain.lines[0].contains("&amp;"));
        let json = page("application/vnd.api+json", b"{\n  \"a\": 1\n}").unwrap();
        assert_eq!(json.lines, ["{", "  \"a\": 1", "}"]);
        assert!(
            page("application/pdf", b"%PDF")
                .unwrap_err()
                .contains("application/pdf")
        );
        assert!(page("text/plain", b"a\0b").is_err());
    }

    #[test]
    fn old_pages_keep_their_letters() {
        let old = b"<meta charset=\"windows-1252\"><p>caf\xe9 \x93x\x94 \x80";
        assert_eq!(page("text/html", old).unwrap().lines, ["café “x” €"]);
        let named = page("text/plain; charset=\"ISO-8859-1\"", b"\xe9").unwrap();
        assert_eq!(named.lines, ["é"]);
        let new = "<meta charset=utf-8><p>șțăîâ".as_bytes();
        assert_eq!(page("text/html", new).unwrap().lines, ["șțăîâ"]);
    }

    #[test]
    fn long_lines_are_split_and_unseen_letters_left_out() {
        let text = "ș ".repeat(1000) + "\n\n\n\nend\u{200b}\u{e0041}\u{202e}\r\n\n";
        let lines = page("text/plain", text.as_bytes()).unwrap().lines;
        assert!(lines.iter().all(|line| line.len() <= LONGEST_LINE));
        assert_eq!(lines.iter().filter(|line| line.is_empty()).count(), 1);
        assert_eq!(lines.last().unwrap(), "end");
        let words: usize = lines.iter().map(|line| line.matches('ș').count()).sum();
        assert_eq!(words, 1000);
    }
}
