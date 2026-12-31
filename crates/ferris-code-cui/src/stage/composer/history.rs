#[derive(Default)]
pub struct History {
    sent: Vec<String>,
    place: Option<usize>,
    draft: String,
}

impl History {
    pub fn add(&mut self, text: &str) {
        self.place = None;
        if self.sent.last().is_none_or(|last| last != text) {
            self.sent.push(text.to_owned());
        }
    }

    pub fn is_walked(&self) -> bool {
        self.place.is_some()
    }

    pub fn leave(&mut self) {
        self.place = None;
    }

    pub fn earlier(&mut self, now: &str) -> Option<String> {
        let place = self.place.unwrap_or(self.sent.len()).checked_sub(1)?;
        if self.place.is_none() {
            now.clone_into(&mut self.draft);
        }
        self.place = Some(place);
        self.sent.get(place).cloned()
    }

    pub fn later(&mut self) -> Option<String> {
        let place = self.place? + 1;
        if let Some(text) = self.sent.get(place) {
            self.place = Some(place);
            return Some(text.clone());
        }
        self.place = None;
        Some(std::mem::take(&mut self.draft))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_was_sent_comes_back_and_the_draft_is_not_lost() {
        let mut history = History::default();
        assert_eq!(history.earlier("dra"), None);
        for text in ["one", "two", "two"] {
            history.add(text);
        }
        assert_eq!(history.earlier("dra").as_deref(), Some("two"));
        assert_eq!(history.earlier("two").as_deref(), Some("one"));
        assert_eq!(history.earlier("one"), None);
        assert_eq!(history.later().as_deref(), Some("two"));
        assert_eq!(history.later().as_deref(), Some("dra"));
        assert_eq!(history.later(), None);
    }
}
