use std::collections::BTreeMap;

const FENCE: &str = "---";

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct FrontMatter(BTreeMap<String, Field>);

#[derive(Debug, Clone, PartialEq, Eq)]
enum Field {
    Text(String),
    List(Vec<String>),
}

impl FrontMatter {
    pub fn split(text: &str) -> (Self, &str) {
        let text = text.trim_start_matches('\u{feff}');
        let mut lines = text.split_inclusive('\n');
        let Some(first) = lines.next().filter(|line| line.trim_end() == FENCE) else {
            return (Self::default(), text);
        };
        let start = first.len();
        let mut end = start;
        for line in lines {
            if line.trim_end() == FENCE {
                let body = &text[end + line.len()..];
                return (Self::read(&text[start..end]), body);
            }
            end += line.len();
        }
        (Self::default(), text)
    }

    fn read(head: &str) -> Self {
        let mut fields = BTreeMap::new();
        let mut lines = head.lines().peekable();
        while let Some(line) = lines.next() {
            let mut below = Vec::new();
            while let Some(next) = lines.next_if(|next| belongs_above(next)) {
                below.push(next);
            }
            if let Some((name, value)) = line.split_once(':')
                && !line.starts_with('#')
                && (value.is_empty() || value.starts_with(char::is_whitespace))
            {
                fields.insert(name.trim().to_owned(), field(value.trim(), &below));
            }
        }
        Self(fields)
    }

    pub fn text(&self, name: &str) -> Option<String> {
        let text = match self.0.get(name)? {
            Field::Text(text) => text.trim().to_owned(),
            Field::List(items) => items.join(", "),
        };
        (!text.is_empty()).then_some(text)
    }

    pub fn has(&self, name: &str) -> bool {
        let field = self.0.get(name);
        field.is_some_and(|field| *field != Field::Text(String::new()))
    }

    pub fn list(&self, name: &str, between: impl Fn(char) -> bool) -> Vec<String> {
        let items = match self.0.get(name) {
            None => Vec::new(),
            Some(Field::List(items)) => items.clone(),
            Some(Field::Text(text)) => text.split(between).map(str::to_owned).collect(),
        };
        let items = items.into_iter().map(|item| item.trim().to_owned());
        items.filter(|item| !item.is_empty()).collect()
    }

    pub fn flag(&self, name: &str, usual: bool) -> bool {
        match self.text(name).map(|text| text.to_lowercase()).as_deref() {
            Some("true" | "yes" | "on" | "1") => true,
            Some("false" | "no" | "off" | "0") => false,
            _ => usual,
        }
    }
}

fn belongs_above(line: &str) -> bool {
    line.trim().is_empty() || line.starts_with(char::is_whitespace) || line.starts_with("- ")
}

fn field(value: &str, below: &[&str]) -> Field {
    if let Some(style) = value.strip_prefix(['|', '>'])
        && style.chars().all(|c| matches!(c, '-' | '+' | '0'..='9'))
    {
        return Field::Text(block(value.starts_with('>'), below));
    }
    let below = below.iter().map(|line| line.trim());
    let mut below: Vec<&str> = below.filter(|line| !line.is_empty()).collect();
    if value.is_empty() && below.iter().any(|line| line.starts_with("- ")) {
        let items = below.iter().filter_map(|line| line.strip_prefix("- "));
        return Field::List(items.map(scalar).collect());
    }
    below.insert(0, value);
    let whole = below.join(" ");
    let whole = whole.trim();
    match whole.strip_prefix('[').and_then(|w| w.strip_suffix(']')) {
        Some(items) => Field::List(items.split(',').map(scalar).collect()),
        None => Field::Text(scalar(whole)),
    }
}

fn block(folded: bool, lines: &[&str]) -> String {
    let indent = |line: &&&str| line.len() - line.trim_start().len();
    let written = lines.iter().filter(|line| !line.trim().is_empty());
    let margin = written.map(|line| indent(&line)).min().unwrap_or(0);
    let lines = lines.iter().map(|line| line.get(margin..).unwrap_or(""));
    if !folded {
        return lines.collect::<Vec<_>>().join("\n");
    }
    let mut out = String::new();
    for line in lines.map(str::trim) {
        if line.is_empty() {
            out.push('\n');
        } else {
            if !out.is_empty() && !out.ends_with('\n') {
                out.push(' ');
            }
            out += line;
        }
    }
    out
}

fn scalar(text: &str) -> String {
    let text = text.trim();
    let quoted = |mark: char| {
        let inside = text.strip_prefix(mark)?.strip_suffix(mark)?;
        Some(inside)
    };
    if let Some(inside) = quoted('"') {
        return inside.replace("\\\"", "\"").replace("\\\\", "\\");
    }
    if let Some(inside) = quoted('\'') {
        return inside.replace("''", "'");
    }
    let end = text.find(" #").unwrap_or(text.len());
    text[..end].trim_end().to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    const SKILL: &str = "\
---
name: review
description: >-
  Looks at a change
  and names its problems.

  Use it before a commit.
argument-hint: \"[file] \\\"why\\\"\"
user-invocable: No
allowed-tools: Read, Grep  # only these
arguments: [issue, 'branch']
paths:
  - src/**
- tests/**
note: 'it''s: fine'
long: one
  two
metadata:
  author: someone
---
# Review
---
Look at it.
";

    #[test]
    fn the_usual_ways_to_write_a_field_are_read() {
        let (head, body) = FrontMatter::split(SKILL);
        assert_eq!(body, "# Review\n---\nLook at it.\n");
        let text = |name| head.text(name).unwrap();
        assert_eq!(text("name"), "review");
        assert_eq!(
            text("description"),
            "Looks at a change and names its problems.\nUse it before a commit."
        );
        assert_eq!(text("argument-hint"), "[file] \"why\"");
        assert_eq!(text("note"), "it's: fine");
        assert_eq!(text("long"), "one two");
        let comma = |c| c == ',';
        assert_eq!(head.list("allowed-tools", comma), ["Read", "Grep"]);
        assert_eq!(head.list("arguments", comma), ["issue", "branch"]);
        assert_eq!(head.list("paths", comma), ["src/**", "tests/**"]);
        assert!(!head.flag("user-invocable", true));
        assert!(head.flag("missing", true));
        assert_eq!(head.text("author"), None);
        assert!(head.has("paths") && head.has("note") && !head.has("author"));
        let (empty, _) = FrontMatter::split("---\nnothing:\nnone: []\n---\n");
        assert!(empty.has("none") && !empty.has("nothing"));
    }

    #[test]
    fn text_without_front_matter_stays_whole() {
        for text in [
            "# Title\n---\nname: x\n---\n",
            "---\nname: never closed\n",
            "",
        ] {
            assert_eq!(FrontMatter::split(text), (FrontMatter::default(), text));
        }
        let windows = "\u{feff}---\r\nname: a\r\n---\r\nBody";
        let (head, body) = FrontMatter::split(windows);
        assert_eq!((head.text("name").as_deref(), body), (Some("a"), "Body"));
    }
}
