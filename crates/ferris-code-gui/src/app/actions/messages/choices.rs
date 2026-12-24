use common::{Choice, ClientRequest, PermissionMode};

use crate::app::FerrisCodeApp;
use crate::state::{Dialog, View};

impl FerrisCodeApp {
    pub(in crate::app::actions) fn set_mode(&mut self, mode: PermissionMode, as_usual: bool) {
        if mode.never_asks() && !self.state.prefs.knows_full_auto {
            self.state.dialog = Some(Dialog::FullAuto { as_usual });
        } else if as_usual {
            self.state.prefs.mode = mode;
            self.state.composer.usual.mode = mode;
        } else {
            self.choose(|choice| choice.mode = mode);
        }
    }

    pub(in crate::app::actions) fn choose(&mut self, change: impl FnOnce(&mut Choice)) {
        let View::Session(session) = self.state.view else {
            change(&mut self.state.composer.usual);
            return;
        };
        let mut choice = self.state.choice(&self.store);
        change(&mut choice);
        if self.store.online() {
            self.store.choose(session, &choice);
        }
        self.request(ClientRequest::Choose { session, choice });
    }
}
