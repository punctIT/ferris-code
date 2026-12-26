use common::SessionId;

use crate::sessions::hub::Hub;
use crate::sessions::session::Session;

const KEPT_OPEN: usize = 10;

impl Hub {
    pub(super) fn was_opened(&mut self, id: SessionId) {
        for id in [Some(id), self.parent_of(id)].into_iter().flatten() {
            self.opened.retain(|known| *known != id);
            self.opened.insert(0, id);
        }
        self.opened.truncate(KEPT_OPEN);
        self.may_let_go = true;
    }

    pub(in crate::sessions::hub) fn let_go_of_the_unused(&mut self) {
        if !std::mem::take(&mut self.may_let_go) || !self.archive.is_on_disk() {
            return;
        }
        let known = self.sessions.iter().filter(|s| s.talk.is_some());
        let (helpers, leads): (Vec<_>, Vec<_>) = known
            .map(|s| s.summary.id)
            .partition(|id| self.parent_of(*id).is_some());
        for id in helpers.into_iter().chain(leads) {
            if !self.is_needed(id)
                && let Some(session) = self.session_mut(id)
            {
                session.talk = None;
            }
        }
    }

    fn is_needed(&self, id: SessionId) -> bool {
        let is_shown = self.windows.iter().any(|window| window.shows(id));
        let mut children = self.sessions.iter();
        is_shown
            || self.opened.contains(&id)
            || self.session(id).is_some_and(Session::is_in_use)
            || children.any(|s| s.summary.parent == Some(id) && (s.talk.is_some() || s.is_in_use()))
    }
}
