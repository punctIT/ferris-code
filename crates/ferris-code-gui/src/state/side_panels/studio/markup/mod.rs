#[cfg(test)]
mod tests;

use std::ops::Range;

const EMPTY: [&str; 14] = [
    "area", "base", "br", "col", "embed", "hr", "img", "input", "link", "meta", "param", "source",
    "track", "wbr",
];
const ONLY_TEXT: [&str; 8] = [
    "script", "style", "textarea", "title", "noscript", "iframe", "xmp", "noembed",
];
const END_A_PARAGRAPH: [&str; 27] = [
    "address",
    "article",
    "aside",
    "blockquote",
    "details",
    "div",
    "dl",
    "fieldset",
    "figure",
    "footer",
    "form",
    "h1",
    "h2",
    "h3",
    "h4",
    "h5",
    "h6",
    "header",
    "hr",
    "main",
    "nav",
    "ol",
    "p",
    "pre",
    "section",
    "table",
    "ul",
];
const SIGNS: [(&str, &str); 6] = [
    ("&nbsp;", " "),
    ("&lt;", "<"),
    ("&gt;", ">"),
    ("&quot;", "\""),
    ("&#39;", "'"),
    ("&amp;", "&"),
];
const MARK: &str = "data-ferris";
const NARROWEST: u32 = 240;
const WIDEST: u32 = 2560;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Part {
    pub name: String,
    pub open: Range<usize>,
    pub close: Range<usize>,
    pub parent: Option<usize>,
}

impl Part {
    pub fn whole(&self) -> Range<usize> {
        self.open.start..self.close.end
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Markup {
    pub parts: Vec<Part>,
    begins: usize,
}

struct Reader<'a> {
    text: &'a str,
    at: usize,
    markup: Markup,
    open: Vec<usize>,
}

fn is_blank(byte: u8) -> bool {
    byte.is_ascii_whitespace()
}

fn ends(open: &str, new: &str) -> bool {
    match open {
        "p" => END_A_PARAGRAPH.contains(&new),
        "li" => new == "li",
        "dt" | "dd" => matches!(new, "dt" | "dd"),
        "option" => matches!(new, "option" | "optgroup"),
        "td" | "th" => matches!(new, "td" | "th" | "tr" | "tbody" | "tfoot"),
        "tr" => matches!(new, "tr" | "tbody" | "tfoot"),
        "thead" | "tbody" => matches!(new, "tbody" | "tfoot"),
        _ => false,
    }
}

impl<'a> Reader<'a> {
    fn rest(&self) -> &'a str {
        self.text.get(self.at..).unwrap_or_default()
    }

    fn skip_past(&mut self, end: &str) {
        let found = self.rest().find(end).map(|at| self.at + at + end.len());
        self.at = found.unwrap_or(self.text.len());
    }

    fn name(&self) -> &'a str {
        let rest = self.rest();
        let end = rest.find(|c: char| c.is_ascii_whitespace() || matches!(c, '>' | '/'));
        &rest[..end.unwrap_or(rest.len())]
    }

    fn end_of_tag(&self) -> usize {
        let bytes = self.text.as_bytes();
        let mut at = self.at;
        let mut quote = None;
        let mut after_equals = false;
        while let Some(&byte) = bytes.get(at) {
            at += 1;
            match quote {
                Some(mark) if byte == mark => quote = None,
                Some(_) => {}
                None if byte == b'>' => return at,
                None if after_equals && matches!(byte, b'"' | b'\'') => quote = Some(byte),
                None => {}
            }
            after_equals = byte == b'=' || (after_equals && is_blank(byte));
        }
        at
    }

    fn end_the_last(&mut self, close: Range<usize>) {
        if let Some(last) = self.open.pop() {
            self.markup.parts[last].close = close;
        }
    }

    fn opened(&mut self, start: usize) {
        self.at = start + 1;
        let name = self.name().to_ascii_lowercase();
        let end = self.end_of_tag();
        while let Some(last) = self.open.last()
            && ends(&self.markup.parts[*last].name, &name)
        {
            self.end_the_last(start..start);
        }
        let parts = &self.markup.parts;
        let drawn = self.open.iter().any(|i| parts[*i].name == "svg");
        let ends_itself = self.text[..end].ends_with("/>") && (drawn || name == "svg");
        let stays_open = !ends_itself && !EMPTY.contains(&name.as_str());
        if name == "head" || (name == "html" && self.markup.begins == 0) {
            self.markup.begins = end;
        }
        let only_text = ONLY_TEXT.contains(&name.as_str()) && !drawn;
        self.markup.parts.push(Part {
            name: name.clone(),
            open: start..end,
            close: end..end,
            parent: self.open.last().copied(),
        });
        self.at = end;
        if stays_open {
            self.open.push(self.markup.parts.len() - 1);
            if only_text {
                self.skip_text(&name);
            }
        }
    }

    fn skip_text(&mut self, name: &str) {
        let end = format!("</{name}");
        let rest = self.rest().as_bytes();
        let found = rest
            .windows(end.len())
            .position(|bytes| bytes.eq_ignore_ascii_case(end.as_bytes()));
        self.at = found.map_or(self.text.len(), |at| self.at + at);
    }

    fn closed(&mut self, start: usize) {
        self.at = start + 2;
        let name = self.name().to_ascii_lowercase();
        self.at = self.end_of_tag();
        let parts = &self.markup.parts;
        let Some(known) = self.open.iter().rposition(|i| parts[*i].name == name) else {
            return;
        };
        while self.open.len() > known + 1 {
            self.end_the_last(start..start);
        }
        self.end_the_last(start..self.at);
    }

    fn read(mut self) -> Markup {
        while let Some(next) = self.rest().find('<') {
            let start = self.at + next;
            self.at = start;
            let mut after = self.rest()[1..].chars();
            match after.next() {
                Some('!') if self.rest().starts_with("<!--") => {
                    self.at += 4;
                    self.skip_past("-->");
                }
                Some('!') => {
                    let is_first = self.markup.parts.is_empty();
                    self.skip_past(">");
                    if is_first {
                        self.markup.begins = self.at;
                    }
                }
                Some('?') => self.skip_past(">"),
                Some('/') if after.next().is_some_and(|c| c.is_ascii_alphabetic()) => {
                    self.closed(start);
                }
                Some(c) if c.is_ascii_alphabetic() => self.opened(start),
                _ => self.at += 1,
            }
        }
        let end = self.text.len();
        while !self.open.is_empty() {
            self.end_the_last(end..end);
        }
        self.markup
    }
}

impl Markup {
    pub fn read(text: &str) -> Self {
        let reader = Reader {
            text,
            at: 0,
            markup: Self::default(),
            open: Vec::new(),
        };
        reader.read()
    }

    pub fn numbered(&self, text: &str) -> String {
        let mut out = String::with_capacity(text.len() + self.parts.len() * 24);
        let mut from = 0;
        for (i, part) in self.parts.iter().enumerate() {
            let after_name = part.open.start + 1 + part.name.len();
            out += &text[from..after_name];
            out += &format!(" {MARK}=\"{i}\"");
            from = after_name;
        }
        out + &text[from..]
    }

    pub fn with_script(&self, text: &str, script: &str) -> String {
        let (before, after) = text.split_at(self.begins);
        format!("{before}<script>{script}</script>{after}")
    }

    pub fn width(&self, text: &str) -> Option<u32> {
        let mut heads = self.parts.iter().filter(|part| part.name == "meta");
        let tag = heads.find_map(|part| {
            let tag = text[part.open.clone()].to_ascii_lowercase();
            tag.contains("viewport").then_some(tag)
        })?;
        let (_, after) = tag.split_once("width=")?;
        let end = after.find(|c: char| !c.is_ascii_digit());
        let width = after[..end.unwrap_or(after.len())].parse().ok()?;
        (NARROWEST..=WIDEST).contains(&width).then_some(width)
    }

    pub fn inside(&self, part: usize) -> Option<Range<usize>> {
        let part = self.parts.get(part)?;
        let can_hold = !EMPTY.contains(&part.name.as_str());
        can_hold.then_some(part.open.end..part.close.start)
    }

    pub fn words(&self, text: &str, part: usize) -> String {
        let Some(inside) = self.inside(part) else {
            return String::new();
        };
        let mut words = String::new();
        let mut is_tag = false;
        for c in text[inside].chars() {
            match c {
                '<' => {
                    is_tag = true;
                    words.push(' ');
                }
                '>' if is_tag => is_tag = false,
                _ if !is_tag => words.push(c),
                _ => {}
            }
        }
        for (written, c) in SIGNS {
            words = words.replace(written, c);
        }
        words.split_whitespace().collect::<Vec<_>>().join(" ")
    }

    pub fn end_of_page(&self, text: &str) -> usize {
        let named = |name: &str| self.parts.iter().find(|part| part.name == name);
        let holder = named("body").or_else(|| named("html"));
        holder.map_or(text.len(), |part| part.close.start)
    }

    pub fn starting_at(&self, place: usize) -> Option<usize> {
        self.parts.iter().position(|part| part.open.start == place)
    }
}
