use std::ops::Range;

use crate::state::composer::suggestions::Typed;

#[derive(Default)]
pub struct SuggestionList {
    pub open: bool,
    pub selected: usize,
    pub place: Range<usize>,
    pub cursor: Option<usize>,
    typed: String,
    dismissed: bool,
}

impl SuggestionList {
    pub fn follow(&mut self, typed: &Typed, found: usize) -> bool {
        let started = self.typed.is_empty();
        self.place = typed.place();
        let typed = typed.key();
        if self.typed != typed {
            self.typed = typed;
            self.selected = 0;
            self.dismissed = false;
        }
        self.open = found > 0 && !self.dismissed;
        self.selected = self.selected.min(found.saturating_sub(1));
        started
    }

    pub fn close(&mut self) {
        self.open = false;
        self.typed.clear();
    }

    pub fn dismiss(&mut self) {
        self.open = false;
        self.dismissed = true;
    }

    pub fn step(&mut self, forward: bool, count: usize) {
        let count = count.max(1);
        let step = if forward { 1 } else { count - 1 };
        self.selected = (self.selected + step) % count;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_list_follows_what_is_typed() {
        let typed = |text: &str| Typed::at(text, None).unwrap();
        for [first, second, third] in [["/", "/r", "/rx"], ["a @", "a @r", "a @rx"]] {
            let mut list = SuggestionList::default();
            assert!(list.follow(&typed(first), 3) && list.open);
            list.step(false, 3);
            assert_eq!(list.selected, 2);
            assert!(!list.follow(&typed(first), 3));
            list.dismiss();
            list.follow(&typed(first), 3);
            assert!(!list.open);
            list.follow(&typed(second), 2);
            assert_eq!((list.open, list.selected), (true, 0));
            list.follow(&typed(third), 0);
            assert!(!list.open);
            list.close();
            assert!(list.follow(&typed(first), 3));
        }
    }
}
