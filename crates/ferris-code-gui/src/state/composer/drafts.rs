use std::collections::HashMap;
use std::mem;

use common::SessionId;

use crate::state::composer::suggestions::SuggestionList;
use crate::state::{ComposerState, View, Written};

#[derive(Debug, Default, PartialEq, Eq)]
struct Draft {
    text: String,
    attachments: Vec<String>,
}

#[derive(Default)]
pub struct Drafts(HashMap<View, Draft>);

impl Drafts {
    pub fn turn(&mut self, composer: &mut ComposerState, from: View, to: View) {
        if !composer.is_empty() {
            let draft = Draft {
                text: mem::take(&mut composer.text),
                attachments: mem::take(&mut composer.attachments),
            };
            self.0.insert(from, draft);
        }
        let draft = self.0.remove(&to).unwrap_or_default();
        composer.suggestions = SuggestionList::default();
        composer.suggestions.cursor = Some(draft.text.chars().count());
        composer.text = draft.text;
        composer.attachments = draft.attachments;
    }

    pub fn keep(&mut self, view: View, written: Written) {
        self.0.entry(view).or_insert(Draft {
            text: written.text,
            attachments: written.pictures,
        });
    }

    pub fn forget(&mut self, session: SessionId) {
        self.0.remove(&View::Session(session));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const HERE: View = View::Session(SessionId(1));
    const THERE: View = View::Session(SessionId(2));

    #[test]
    fn every_page_keeps_what_was_written_in_it() {
        let mut drafts = Drafts::default();
        let mut composer = ComposerState {
            text: "For țhe first".into(),
            ..Default::default()
        };
        composer.attach("/a.png".into());
        drafts.turn(&mut composer, HERE, THERE);
        assert!(composer.is_empty());
        composer.text = "For the second".into();
        drafts.turn(&mut composer, THERE, HERE);
        assert_eq!(composer.text, "For țhe first");
        assert_eq!(composer.attachments, ["/a.png"]);
        assert_eq!(composer.suggestions.cursor, Some(13));
        composer.text.clear();
        composer.attachments.clear();
        drafts.turn(&mut composer, HERE, THERE);
        assert_eq!(composer.text, "For the second");
        drafts.turn(&mut composer, THERE, HERE);
        assert!(composer.is_empty());
        drafts.forget(SessionId(2));
        drafts.turn(&mut composer, HERE, THERE);
        assert!(composer.is_empty());
    }

    #[test]
    fn a_prompt_that_comes_back_never_replaces_a_draft() {
        let mut drafts = Drafts::default();
        let mut composer = ComposerState::default();
        let written = |text: &str| Written {
            text: text.into(),
            pictures: Vec::new(),
        };
        drafts.keep(View::NewSession, written("First"));
        drafts.keep(View::NewSession, written("Second"));
        drafts.turn(&mut composer, HERE, View::NewSession);
        assert_eq!(composer.text, "First");
    }
}
