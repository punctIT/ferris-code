use std::time::Instant;

use common::{Activity, Block, MessageId, SessionId, Subagent, SubagentState};

use crate::sessions::hub::Hub;

const ASLEEP: &str = "Waiting for a command";

impl Hub {
    pub(in crate::sessions::hub::answering) fn change_card(
        &mut self,
        helper: SessionId,
        change: impl FnOnce(&mut Subagent),
    ) -> Option<(SessionId, MessageId)> {
        let lead = self.lead_of(helper)?;
        let (message, place, mut agent) = self.session(lead)?.card_of(helper)?;
        change(&mut agent);
        self.replace_block_of(lead, message, place, Block::Agent(agent));
        Some((lead, message))
    }

    pub(in crate::sessions::hub::answering) fn helper_ended(
        &mut self,
        id: SessionId,
        began: Option<Instant>,
        how: SubagentState,
    ) {
        let seconds = began.map_or(0, |began| began.elapsed().as_secs());
        self.card_ends(id, how, u32::try_from(seconds).unwrap_or(u32::MAX));
    }

    pub(super) fn card_ends(&mut self, id: SessionId, how: SubagentState, seconds: u32) {
        let changed = self.change_card(id, |agent| {
            agent.state = how;
            agent.doing = None;
            agent.seconds = agent.seconds.saturating_add(seconds);
        });
        let Some((lead, message)) = changed else {
            return;
        };
        let run = self.session(lead).and_then(|s| s.run.as_ref());
        if run.and_then(|run| run.message) != Some(message) {
            self.save_message(lead, message);
        }
    }

    pub(in crate::sessions::hub) fn helper_is_now(&mut self, id: SessionId, activity: Activity) {
        let state = match activity {
            Activity::Idle | Activity::Done => None,
            Activity::Queued => Some(SubagentState::Queued),
            Activity::NeedsInput => Some(SubagentState::NeedsInput),
            _ => Some(SubagentState::Working),
        };
        if let Some(state) = state {
            let _ = self.change_card(id, |agent| agent.state = state);
        }
        if let Some(lead) = self.lead_of(id) {
            self.lead_is_now(lead);
        }
    }

    pub(in crate::sessions::hub::answering) fn falls_asleep(&mut self, id: SessionId) {
        let _ = self.change_card(id, |agent| agent.doing = Some(ASLEEP.into()));
        self.set_activity(id, Activity::Asleep);
    }

    pub(in crate::sessions::hub::answering) fn lead_is_now(&mut self, lead: SessionId) {
        let Some(session) = self.session(lead) else {
            return;
        };
        let Some(run) = &session.run else {
            return;
        };
        if run.waits {
            self.set_activity(lead, self.activity_of_crew(lead));
        } else if session.has_open_asks() || session.summary.activity == Activity::NeedsInput {
            self.set_activity(lead, Activity::Working);
        }
    }

    fn activity_of_crew(&self, lead: SessionId) -> Activity {
        let crew = self.sessions.iter();
        let crew = crew.filter(|s| s.summary.is_helper() && s.summary.parent == Some(lead));
        let crew = crew.filter(|s| s.run.is_some());
        let crew: Vec<Activity> = crew.map(|s| s.summary.activity).collect();
        let mut working = crew.iter().filter(|now| **now != Activity::Queued);
        let stuck =
            |now: &&Activity| matches!(now, Activity::Offline | Activity::LimitReached { .. });
        match working.next().filter(stuck) {
            Some(first) if working.all(|now| stuck(&now)) => *first,
            _ => Activity::Working,
        }
    }
}
