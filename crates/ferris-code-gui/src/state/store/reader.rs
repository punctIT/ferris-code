use common::{SessionId, Subagent};

use crate::state::store::OpenSession;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Reader<'a> {
    Everyone,
    Main,
    Agent(&'a Subagent),
}

impl Reader<'_> {
    pub fn name(&self) -> &str {
        match self {
            Self::Everyone => "Everyone at work",
            Self::Main => "Main agent",
            Self::Agent(agent) => &agent.title,
        }
    }

    pub fn session(&self, lead: SessionId) -> Option<SessionId> {
        match self {
            Self::Everyone => None,
            Self::Main => Some(lead),
            Self::Agent(agent) => Some(agent.session),
        }
    }
}

impl OpenSession {
    pub fn anyone_at_work(&self) -> bool {
        self.agents().iter().any(|agent| !agent.state.is_over())
    }

    pub fn reader(&self, chosen: Option<SessionId>) -> Reader<'_> {
        let agent = chosen.and_then(|id| self.agent(id));
        match agent {
            Some(agent) => Reader::Agent(agent),
            None if chosen != Some(self.summary.id) && self.anyone_at_work() => Reader::Everyone,
            None => Reader::Main,
        }
    }
}

#[cfg(test)]
mod tests {
    use common::{
        Activity, Block, BusyFor, Message, MessageId, Role, SessionDetails, SessionKind,
        SessionSummary, SubagentKind, SubagentState,
    };

    use super::*;

    const LEAD: SessionId = SessionId(1);

    fn agent(id: u64, state: SubagentState) -> Block {
        Block::Agent(Subagent {
            session: SessionId(id),
            kind: SubagentKind::General,
            title: format!("Agent {id}"),
            model: None,
            state,
            doing: None,
            steps: 0,
            seconds: 0,
        })
    }

    fn with(agents: Vec<Block>) -> OpenSession {
        let summary = SessionSummary {
            id: LEAD,
            kind: SessionKind::Code,
            title: "Work".into(),
            pinned: false,
            activity: Activity::Idle,
            workspace: None,
            parent: None,
            aside: false,
            choice: None,
        };
        let message = Message {
            id: MessageId(1),
            role: Role::Assistant,
            blocks: agents,
        };
        let (details, busy) = (SessionDetails::default(), BusyFor::default());
        OpenSession::new(summary, vec![message], details, Vec::new(), busy, 0.0)
    }

    #[test]
    fn words_for_the_team_always_have_a_reader() {
        let name = |open: &OpenSession, chosen| {
            let reader = open.reader(chosen);
            (reader.name().to_owned(), reader.session(LEAD))
        };
        let main = || ("Main agent".to_owned(), Some(LEAD));
        let everyone = || ("Everyone at work".to_owned(), None);
        let second = SessionId(3);
        let busy = with(vec![
            agent(2, SubagentState::Working),
            agent(3, SubagentState::Done),
        ]);
        assert_eq!(name(&busy, None), everyone());
        assert_eq!(name(&busy, Some(LEAD)), main());
        assert_eq!(name(&busy, Some(second)), ("Agent 3".into(), Some(second)));
        assert_eq!(name(&busy, Some(SessionId(9))), everyone());
        let over = with(vec![agent(2, SubagentState::Done)]);
        assert_eq!(name(&over, None), main());
        assert_eq!(name(&with(Vec::new()), None), main());
    }
}
