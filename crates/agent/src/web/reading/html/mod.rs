pub(super) mod characters;
mod entities;
mod part;
#[cfg(test)]
mod tests;
mod tokens;
mod writer;

use reqwest::Url;

use crate::web::reading::html::part::Part;
use crate::web::reading::html::tokens::{Token, Tokens};
use crate::web::reading::html::writer::Writer;

const LEAST_OF_MAIN: usize = 200;

pub(super) struct Read {
    pub(super) title: Option<String>,
    pub(super) text: String,
}

#[derive(Default)]
struct Story {
    inside: Option<Part>,
    start: usize,
    text: String,
}

impl Story {
    fn begin(&mut self, name: &str, at: usize) {
        self.inside = Some(Part::new(name));
        self.start = at;
    }

    fn end(&mut self, written: &str) {
        if self.inside.take().is_some() {
            if !self.text.is_empty() {
                self.text += "\n\n";
            }
            self.text += written.get(self.start..).unwrap_or_default().trim();
        }
    }
}

pub(super) fn read(html: &str, address: &Url) -> Read {
    let mut writer = Writer::new(address);
    let mut hidden: Option<Part> = None;
    let mut main = Story::default();
    let mut articles = Story::default();
    let mut title = None;
    let mut in_title = false;
    for token in Tokens::new(html) {
        if let Some(part) = &mut hidden {
            if !part.ends_with(&token) {
                continue;
            }
            hidden = None;
            if matches!(token, Token::Close(_)) {
                continue;
            }
        }
        match &token {
            Token::Text(text) if in_title => {
                let text = entities::decoded(text);
                let words: Vec<&str> = text.split_whitespace().collect();
                title = title.or_else(|| Some(words.join(" ")).filter(|title| !title.is_empty()));
            }
            Token::Text(text) => writer.text(&entities::decoded(text)),
            Token::Open(tag) => {
                let in_story = main.inside.is_some() || articles.inside.is_some();
                if tag.is_hidden(in_story) {
                    hidden = tag.has_end().then(|| Part::new(&tag.name));
                    continue;
                }
                in_title = tag.name == "title";
                for (story, starts) in [
                    (&mut main, tag.is_main()),
                    (&mut articles, tag.name == "article"),
                ] {
                    match &mut story.inside {
                        Some(part) => {
                            part.ends_with(&token);
                        }
                        None if starts => story.begin(&tag.name, writer.written().len()),
                        None => {}
                    }
                }
                writer.open(tag);
            }
            Token::Close(name) => {
                in_title = false;
                writer.close(name);
                for story in [&mut main, &mut articles] {
                    let part = story.inside.as_mut();
                    if part.is_some_and(|part| part.ends_with(&token)) {
                        story.end(writer.written());
                    }
                }
            }
        }
    }
    let whole = writer.finish();
    main.end(&whole);
    articles.end(&whole);
    let text = if main.text.len() >= LEAST_OF_MAIN.min(whole.len() / 5) && !main.text.is_empty() {
        main.text
    } else if articles.text.len() > whole.len() / 2 {
        articles.text
    } else {
        whole
    };
    Read { title, text }
}
