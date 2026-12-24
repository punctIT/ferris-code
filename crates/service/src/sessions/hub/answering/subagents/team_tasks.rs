use common::{ServerEvent, SessionId, TeamChange, TeamTask};

use crate::sessions::hub::Hub;
use crate::sessions::hub::publishing::To;
use crate::sessions::session::archive::Record;

impl Hub {
    pub(in crate::sessions::hub::answering) fn team_tasks_changed(
        &mut self,
        by: SessionId,
        change: TeamChange,
    ) {
        let lead = self.lead_of(by).unwrap_or(by);
        let Some(session) = self.session_mut(lead) else {
            return;
        };
        let talk = session.talk.get_or_insert_default();
        change.clone().apply(&mut talk.team_tasks);
        self.save(lead, &Record::TeamTasks(change.clone()));
        let changed = ServerEvent::TeamTasksChanged {
            session: lead,
            change,
        };
        self.emit(To::Everyone, &changed);
    }

    pub(in crate::sessions::hub::answering) fn put_down_tasks(&mut self, lead: SessionId) {
        let talk = self.session_mut(lead).and_then(|s| s.talk.as_mut());
        let tasks = talk.into_iter().flat_map(|talk| &mut talk.team_tasks);
        let put_down = tasks.filter_map(|task| task.put_down().then(|| task.clone()));
        let tasks: Vec<TeamTask> = put_down.collect();
        if !tasks.is_empty() {
            let is_new = false;
            self.team_tasks_changed(lead, TeamChange { is_new, tasks });
        }
    }
}
