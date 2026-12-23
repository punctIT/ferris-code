use crate::web::reading::html::entities;

const MOST_ATTRIBUTES: usize = 60;
const WITHOUT_END: [&str; 14] = [
    "area", "base", "br", "col", "embed", "hr", "img", "input", "link", "meta", "param", "source",
    "track", "wbr",
];
const NOT_MARKUP: [&str; 8] = [
    "script", "style", "textarea", "title", "iframe", "noscript", "noembed", "xmp",
];
const NOT_THE_STORY: [&str; 19] = [
    "script", "style", "noscript", "template", "iframe", "noembed", "object", "svg", "canvas",
    "audio", "video", "nav", "footer", "button", "select", "textarea", "input", "dialog",
    "datalist",
];
const AROUND_IT: [&str; 8] = [
    "navigation",
    "search",
    "contentinfo",
    "complementary",
    "dialog",
    "alertdialog",
    "menu",
    "menubar",
];

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Token<'a> {
    Text(&'a str),
    Open(Tag),
    Close(String),
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(super) struct Tag {
    pub(super) name: String,
    attributes: Vec<(String, String)>,
}

impl Tag {
    pub(super) fn get(&self, name: &str) -> Option<&str> {
        let mut attributes = self.attributes.iter();
        let found = attributes.find(|(known, _)| known == name);
        found.map(|(_, value)| value.as_str())
    }

    pub(super) fn has_end(&self) -> bool {
        !WITHOUT_END.contains(&self.name.as_str())
    }

    pub(super) fn is_main(&self) -> bool {
        self.name == "main" || self.get("role") == Some("main")
    }

    pub(super) fn is_hidden(&self, in_story: bool) -> bool {
        let around = |role: &str| AROUND_IT.contains(&role);
        NOT_THE_STORY.contains(&self.name.as_str())
            || (self.name == "aside" && !in_story)
            || self.get("hidden").is_some_and(|how| how != "until-found")
            || self.get("aria-hidden") == Some("true")
            || self.get("role").is_some_and(around)
            || self.get("style").is_some_and(hides)
    }
}

fn hides(style: &str) -> bool {
    let mut style = style.to_ascii_lowercase();
    style.retain(|c| !c.is_whitespace());
    style.split(';').any(|rule| {
        let rule = rule.trim_end_matches("!important");
        matches!(
            rule,
            "display:none" | "visibility:hidden" | "font-size:0" | "font-size:0px"
        )
    })
}

pub(super) struct Tokens<'a> {
    text: &'a str,
    lower: String,
    at: usize,
    until: Option<String>,
}

impl<'a> Tokens<'a> {
    pub(super) fn new(text: &'a str) -> Self {
        Self {
            text,
            lower: text.to_ascii_lowercase(),
            at: 0,
            until: None,
        }
    }

    fn rest(&self) -> &'a str {
        &self.text[self.at..]
    }

    fn skip_to(&mut self, end: &str) {
        let found = self.rest().find(end);
        self.at = found.map_or(self.text.len(), |found| self.at + found + end.len());
    }

    fn not_markup(&mut self, name: &str) -> Option<Token<'a>> {
        let rest = &self.lower[self.at..];
        let end = rest.find(&format!("</{name}")).unwrap_or(rest.len());
        let text = &self.text[self.at..self.at + end];
        self.at += end;
        (!text.is_empty()).then_some(Token::Text(text))
    }

    fn text(&mut self) -> Token<'a> {
        let rest = self.rest();
        let first = rest.chars().next().map_or(0, char::len_utf8);
        let end = rest[first..].find('<');
        let end = end.map_or(rest.len(), |end| end + first);
        self.at += end;
        Token::Text(&rest[..end])
    }

    fn name(&self, from: usize) -> usize {
        let rest = &self.text[from..];
        let ends = |c: char| c.is_ascii_whitespace() || matches!(c, '/' | '>');
        from + rest.find(ends).unwrap_or(rest.len())
    }

    fn close(&mut self) -> Token<'a> {
        let end = self.name(self.at + 2);
        let name = self.lower[self.at + 2..end].to_owned();
        self.skip_to(">");
        Token::Close(name)
    }

    fn open(&mut self) -> Token<'a> {
        let end = self.name(self.at + 1);
        let mut tag = Tag {
            name: self.lower[self.at + 1..end].to_owned(),
            attributes: Vec::new(),
        };
        self.at = end;
        while let Some((name, value)) = self.attribute() {
            if tag.attributes.len() < MOST_ATTRIBUTES && tag.get(&name).is_none() {
                tag.attributes.push((name, value));
            }
        }
        if NOT_MARKUP.contains(&tag.name.as_str()) {
            self.until = Some(tag.name.clone());
        }
        Token::Open(tag)
    }

    fn attribute(&mut self) -> Option<(String, String)> {
        let blank = |c: char| c.is_ascii_whitespace() || c == '/';
        self.at = self.text.len() - self.rest().trim_start_matches(blank).len();
        let rest = self.rest();
        if rest.is_empty() || rest.starts_with('>') {
            self.at += usize::from(!rest.is_empty());
            return None;
        }
        let ends = |c: char| c.is_ascii_whitespace() || matches!(c, '/' | '>' | '=');
        let first = rest.chars().next().map_or(0, char::len_utf8);
        let end = rest[first..].find(ends).map_or(rest.len(), |i| i + first);
        let name = self.lower[self.at..self.at + end].to_owned();
        self.at += end;
        let Some(value) = self.rest().trim_start().strip_prefix('=') else {
            return Some((name, String::new()));
        };
        let value = value.trim_start();
        self.at = self.text.len() - value.len();
        let quote = value.chars().next().filter(|c| matches!(c, '"' | '\''));
        let (value, all) = match quote {
            Some(quote) => {
                let end = value[1..].find(quote).map_or(value.len(), |i| i + 1);
                (&value[1..end], (end + 1).min(value.len()))
            }
            None => {
                let ends = |c: char| c.is_ascii_whitespace() || c == '>';
                let end = value.find(ends).unwrap_or(value.len());
                (&value[..end], end)
            }
        };
        self.at += all;
        Some((name, entities::decoded(value).into_owned()))
    }
}

impl<'a> Iterator for Tokens<'a> {
    type Item = Token<'a>;

    fn next(&mut self) -> Option<Token<'a>> {
        if let Some(name) = self.until.take()
            && let Some(text) = self.not_markup(&name)
        {
            return Some(text);
        }
        while !self.rest().is_empty() {
            let rest = self.rest();
            let Some(after) = rest.strip_prefix('<') else {
                return Some(self.text());
            };
            let mut after = after.chars();
            match (after.next(), after.next()) {
                _ if rest.starts_with("<!--") => self.skip_to("-->"),
                (Some('!' | '?'), _) => self.skip_to(">"),
                (Some('/'), Some(c)) if c.is_ascii_alphabetic() => return Some(self.close()),
                (Some(c), _) if c.is_ascii_alphabetic() => return Some(self.open()),
                _ => return Some(self.text()),
            }
        }
        None
    }
}
