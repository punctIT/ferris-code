use common::SessionId;

use crate::state::TeamView;

#[derive(Debug, Default)]
pub struct SideDraft {
    pub text: String,
    pub was_shown: bool,
    pub reader: Option<SessionId>,
    pub team: TeamView,
}

impl SideDraft {
    pub fn take_back(&mut self, words: &str) {
        let later = std::mem::take(&mut self.text);
        self.text = match later.trim() {
            "" => words.to_owned(),
            later => format!("{words}\n{later}"),
        };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn words_taken_back_come_before_the_new_ones() {
        let mut draft = SideDraft::default();
        draft.take_back("Make it blue");
        assert_eq!(draft.text, "Make it blue");
        draft.take_back("First test it");
        assert_eq!(draft.text, "First test it\nMake it blue");
    }
}
