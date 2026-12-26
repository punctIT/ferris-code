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

#[cfg(test)]
mod tests {
    use super::*;

    const PAGE: &str = "<!doctype html>\n<html><head><title>a < b</title><style>p > b {}</style></head>\n<body class='a>b'>\n<ul><li>One<li>Two <b>big</b></ul><p>Hi &amp; bye<div>\n  Save <svg viewBox=\"0 0 1 1\"><path d=\"M0\"/></svg>\n</div><img src=x><!-- <i> --></body></html>";

    fn part<'a>(page: &'a str, markup: &Markup, name: &str) -> &'a str {
        let part = markup.parts.iter().find(|part| part.name == name).unwrap();
        &page[part.whole()]
    }

    #[test]
    fn parts_are_found_as_a_browser_finds_them() {
        let markup = Markup::read(PAGE);
        let names: Vec<&str> = markup.parts.iter().map(|p| p.name.as_str()).collect();
        let expected = [
            "html", "head", "title", "style", "body", "ul", "li", "li", "b", "p", "div", "svg",
            "path", "img",
        ];
        assert_eq!(names, expected);
        assert_eq!(part(PAGE, &markup, "li"), "<li>One");
        assert_eq!(&PAGE[markup.parts[7].whole()], "<li>Two <b>big</b>");
        assert_eq!(part(PAGE, &markup, "p"), "<p>Hi &amp; bye");
        assert_eq!(part(PAGE, &markup, "path"), "<path d=\"M0\"/>");
        assert_eq!(part(PAGE, &markup, "img"), "<img src=x>");
        assert!(part(PAGE, &markup, "body").ends_with("</body>"));
        assert_eq!(markup.parts[8].parent, Some(7));
        assert_eq!(markup.parts[13].parent, Some(4));
    }

    #[test]
    fn numbers_and_scripts_go_to_the_right_place() {
        let markup = Markup::read(PAGE);
        let numbered = markup.numbered(PAGE);
        assert!(numbered.contains("<body data-ferris=\"4\" class='a>b'>"));
        assert!(numbered.contains("<img data-ferris=\"13\" src=x>"));
        let with = |page: &str| Markup::read(page).with_script(page, "x");
        assert!(with(PAGE).contains("<head><script>x</script><title>"));
        assert_eq!(
            with("<!doctype html><p>a"),
            "<!doctype html><script>x</script><p>a"
        );
        assert_eq!(with("<p>a"), "<script>x</script><p>a");
    }

    #[test]
    fn a_part_knows_what_is_in_it() {
        let markup = Markup::read(PAGE);
        let inside = |i| markup.inside(i).map(|inside| &PAGE[inside]);
        assert_eq!(inside(6), Some("One"));
        assert_eq!(inside(7), Some("Two <b>big</b>"));
        assert_eq!(inside(13), None);
        assert_eq!(inside(99), None);
        assert_eq!(markup.words(PAGE, 7), "Two big");
        assert_eq!(markup.words(PAGE, 5), "One Two big");
        assert_eq!(markup.words(PAGE, 9), "Hi & bye");
        assert_eq!(markup.words(PAGE, 13), "");
    }

    #[test]
    fn new_parts_go_to_the_end_of_the_page() {
        let end = |page: &str| Markup::read(page).end_of_page(page);
        assert!(PAGE[end(PAGE)..].starts_with("</body>"));
        assert_eq!(end("<p>a"), 4);
        assert_eq!(end("<html><body><p>a</html>"), 16);
    }

    #[test]
    fn a_page_says_how_wide_it_is() {
        let width = |content: &str| {
            let page =
                format!("<meta charset=utf-8><meta name=\"viewport\" content=\"{content}\">");
            Markup::read(&page).width(&page)
        };
        assert_eq!(width("width=390, initial-scale=1"), Some(390));
        assert_eq!(width("width=device-width"), None);
        assert_eq!(width("width=9"), None);
        assert_eq!(Markup::read(PAGE).width(PAGE), None);
    }

    #[test]
    fn broken_pages_do_no_harm() {
        for page in [
            "<", "</", "<p", "<p a=\"", "<!--", "<script>", "</b></p>", "a<b<c", "<a/><",
        ] {
            let markup = Markup::read(page);
            let _ = markup.numbered(page);
            for i in 0..markup.parts.len() {
                let _ = &page[markup.parts[i].whole()];
                let _ = markup.words(page, i);
            }
        }
        for end in 0..PAGE.len() {
            let page = &PAGE[..end];
            let _ = Markup::read(page).numbered(page);
        }
    }
}
