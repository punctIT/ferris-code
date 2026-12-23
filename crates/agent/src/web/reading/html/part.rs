use crate::web::reading::html::tokens::Token;

const END_THEMSELVES: [&str; 9] = ["p", "li", "dt", "dd", "td", "th", "tr", "option", "tbody"];

pub(super) struct Part {
    name: String,
    depth: usize,
}

impl Part {
    pub(super) fn new(name: &str) -> Self {
        Self {
            name: name.to_owned(),
            depth: 1,
        }
    }

    pub(super) fn ends_with(&mut self, token: &Token<'_>) -> bool {
        match token {
            Token::Open(tag) if tag.name == self.name => {
                if END_THEMSELVES.contains(&self.name.as_str()) {
                    return true;
                }
                self.depth += 1;
            }
            Token::Close(name) if *name == self.name => self.depth -= 1,
            _ => {}
        }
        self.depth == 0
    }
}
