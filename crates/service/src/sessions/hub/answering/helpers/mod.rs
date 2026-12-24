mod calling;
mod cards;
mod engine;
mod hiring;
mod letters;
mod team_tasks;

use common::SessionId;

use crate::sessions::hub::Hub;

impl Hub {
    pub(in crate::sessions::hub) fn lead_of(&self, id: SessionId) -> Option<SessionId> {
        let summary = &self.session(id)?.summary;
        summary.parent.filter(|_| !summary.aside)
    }

    pub(in crate::sessions::hub) fn helpers_of(&self, id: SessionId) -> Vec<SessionId> {
        let helpers = self.sessions.iter();
        let helpers = helpers.filter(|s| s.summary.is_helper() && s.summary.parent == Some(id));
        helpers.map(|s| s.summary.id).collect()
    }

    pub(in crate::sessions::hub::answering) fn names_of_helpers(
        &self,
        lead: SessionId,
    ) -> Vec<String> {
        let helpers = self.helpers_of(lead).into_iter();
        let helpers = helpers.filter_map(|helper| self.session(helper));
        helpers.map(|helper| helper.summary.title.clone()).collect()
    }

    pub(in crate::sessions::hub) fn is_helper(&self, id: SessionId) -> bool {
        self.lead_of(id).is_some()
    }
}
