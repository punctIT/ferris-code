use std::collections::HashSet;

use common::{Correspondent, Letter};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TeamLook {
    LettersOf(Option<Correspondent>),
    Tasks,
    Task(u32),
}

#[derive(Debug, Default)]
pub struct TeamView {
    pub letters_of: Option<Correspondent>,
    pub hides_tasks: bool,
    open_tasks: HashSet<u32>,
}

impl TeamView {
    pub fn turn_to(&mut self, look: TeamLook) {
        match look {
            TeamLook::LettersOf(who) => self.letters_of = who,
            TeamLook::Tasks => self.hides_tasks = !self.hides_tasks,
            TeamLook::Task(number) => {
                if !self.open_tasks.remove(&number) {
                    self.open_tasks.insert(number);
                }
            }
        }
    }

    pub fn is_open(&self, task: u32) -> bool {
        self.open_tasks.contains(&task)
    }

    pub fn shows(&self, letter: &Letter) -> bool {
        self.letters_of.as_ref().is_none_or(|who| {
            let is_for_all = letter.to == Correspondent::Everyone;
            letter.from == *who || letter.to == *who || is_for_all
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_messages_are_shown_until_someone_is_chosen() {
        let agent = |name: &str| Correspondent::Agent(name.into());
        let letter = |from, to| Letter {
            from,
            to,
            text: "Hi".into(),
        };
        let letters = [
            letter(agent("A"), agent("B")),
            letter(agent("B"), agent("C")),
            letter(Correspondent::User, Correspondent::Everyone),
            letter(agent("C"), Correspondent::Main),
        ];
        let mut view = TeamView::default();
        let shown = |view: &TeamView| letters.each_ref().map(|letter| view.shows(letter));
        assert_eq!(shown(&view), [true; 4]);
        view.turn_to(TeamLook::LettersOf(Some(agent("A"))));
        assert_eq!(shown(&view), [true, false, true, false]);
        view.turn_to(TeamLook::LettersOf(Some(Correspondent::Main)));
        assert_eq!(shown(&view), [false, false, true, true]);
        view.turn_to(TeamLook::LettersOf(None));
        assert_eq!(shown(&view), [true; 4]);
        view.turn_to(TeamLook::Task(2));
        assert!(view.is_open(2) && !view.is_open(1));
        view.turn_to(TeamLook::Task(2));
        assert!(!view.is_open(2));
    }
}
