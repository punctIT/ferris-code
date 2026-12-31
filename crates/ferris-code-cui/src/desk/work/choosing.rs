use common::{Choice, ClientRequest, Effort, PermissionMode, Thinking};

use crate::desk::{Desk, Dialog};
use crate::look::{self, Light};

impl Desk {
    fn choose(&mut self, change: impl FnOnce(&mut Choice)) {
        let mut choice = self.choice();
        change(&mut choice);
        self.saved.remember(&choice);
        self.keep();
        if let Some(session) = self.shown {
            if self.store.online() {
                self.store.choose(session, &choice);
            }
            self.request(ClientRequest::Choose { session, choice });
        }
        self.marks.something_changed();
    }

    pub(super) fn set_mode(&mut self, mode: PermissionMode) -> Option<Dialog> {
        if mode.never_asks() && !self.knows_full_auto {
            return Some(Dialog::FullAuto);
        }
        self.choose(|choice| choice.mode = mode);
        None
    }

    pub(super) fn use_full_auto(&mut self) {
        self.knows_full_auto = true;
        self.choose(|choice| choice.mode = PermissionMode::FullAuto);
    }

    pub(super) fn choose_model(&mut self, model: String) {
        self.choose(|choice| choice.model = model);
    }

    pub(super) fn choose_effort(&mut self, effort: Option<Effort>) {
        self.choose(|choice| {
            choice.effort = effort;
            choice.thinking = true;
        });
    }

    pub(super) fn turn_thinking(&mut self) {
        let choice = self.choice();
        match self.store.model(&choice.model).map(|model| model.thinking) {
            Some(Thinking::Never) => self.say("This model answers without thinking first."),
            Some(Thinking::Always) if choice.thinking => {
                self.choose(|choice| choice.thinking = false);
                self.say("This model always thinks. Now it thinks as little as it can.");
            }
            _ => self.choose(|choice| choice.thinking = !choice.thinking),
        }
    }

    pub(super) fn turn_light(&mut self) {
        self.saved.light = match self.saved.light {
            Light::Dark => Light::Light,
            Light::Light => Light::Dark,
        };
        look::show(self.saved.light);
        self.keep();
        self.marks.all_changed();
    }

    pub(super) fn turn_still(&mut self) {
        self.saved.is_still = !self.saved.is_still;
        self.keep();
        self.say(if self.saved.is_still {
            "Ferris sits still now."
        } else {
            "Ferris moves again."
        });
    }

    pub(super) fn fold(&mut self, name: String) {
        let folded = &mut self.saved.folded;
        match folded.iter().position(|known| *known == name) {
            Some(place) => drop(folded.remove(place)),
            None => folded.push(name),
        }
        self.keep();
        self.marks.something_changed();
    }

    pub(super) fn show_all(&mut self, name: String) {
        self.unrolled.insert(name);
        self.marks.something_changed();
    }

    pub fn turn_panel(&mut self, panel: Panel) {
        let (is_shown, shows) = match panel {
            Panel::Sessions => (self.shows_sessions, &mut self.saved.shows_sessions),
            Panel::Details => (self.shows_details, &mut self.saved.shows_details),
        };
        *shows = !is_shown;
        self.asked = Some(panel);
        self.keep();
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Panel {
    Sessions,
    Details,
}
