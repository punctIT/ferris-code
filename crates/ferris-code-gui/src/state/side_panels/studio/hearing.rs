use crate::state::side_panels::studio::stage::{At, Heard, Order, Said, Tool};
use crate::state::side_panels::studio::{Board, Known};

impl Board {
    pub fn hear(&mut self, now: f64, heard: Heard) {
        let Heard {
            page,
            edition,
            said,
        } = heard;
        match said {
            Said::Ready => self.begin_again(),
            Said::Arranged(habits) => self.habits = habits,
            Said::Focused => self.attend(page),
            Said::Moved(at) => self.moved(page.as_ref(), at),
            Said::Fitted(screen) => {
                self.attend(page);
                if let Some(design) = self.focused_mut() {
                    design.fit(screen);
                }
                self.step(Order::GoTo);
            }
            Said::Tried => self.hold(Tool::Try),
            Said::Stopped => self.hold(Tool::Change),
            Said::Went(name) => {
                let mut known = self.pages.iter();
                let to = known.find(|page| page.file_name().eq_ignore_ascii_case(&name));
                if let Some(path) = to.map(|page| page.path.clone()) {
                    self.focus_on(Some(path));
                    self.step(Order::GoTo);
                }
            }
            Said::Escaped => {}
            Said::Left => self.let_go(),
            Said::Undone => self.take_back(now, true),
            Said::Redone => self.take_back(now, false),
            Said::Picked(_) | Said::Asked(_) | Said::Rested | Said::Changed(_) => {
                self.attend(page);
                self.hear_of_a_part(now, edition, said);
            }
        }
    }

    fn hear_of_a_part(&mut self, now: f64, edition: Option<u64>, said: Said) {
        let focus = self.focus.clone();
        let Some(page) = self.page(focus.as_ref()) else {
            return;
        };
        if !page.design.is_seen_in(edition) {
            return;
        }
        match said {
            Said::Picked(part) => page.design.chosen = Some(part),
            Said::Asked(part) => self.question = page.design.about(&page.path, part),
            Said::Rested => page.design.rest(),
            Said::Changed(edit) => page.design.edit(now, edit),
            _ => {}
        }
    }

    fn moved(&mut self, path: Option<&String>, at: At) {
        let Some(page) = self.page(path) else {
            return;
        };
        page.place = Some(at);
        if !page.is_a_guest {
            let path = page.path.clone();
            self.moves.push((path, at));
        }
    }

    fn begin_again(&mut self) {
        for page in &mut self.pages {
            page.design.show_again(None);
        }
        self.steps.clear();
        self.known = Known::default();
        if self.focus.is_some() {
            self.step(Order::GoTo);
        }
    }
}
