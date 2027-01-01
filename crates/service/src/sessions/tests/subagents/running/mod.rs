mod conversations;
mod stopping;

use std::fs;

use common::{MessageId, SessionSummary, Subagent, SubagentKind, SubagentState};
use serde_json::{Value, json};

use crate::sessions::tests::project::changing::{Work, write};
use crate::sessions::tests::*;

pub(super) fn errand(kind: &str, title: &str) -> (&'static str, Value) {
    let input = json!({ "kind": kind, "title": title, "task": format!("{title}, please") });
    ("spawn_agent", input)
}

pub(super) fn send(errands: &[(&'static str, Value)]) -> Reply {
    Reply::calls(&[], errands)
}

pub(super) fn asked_to(title: &str) -> String {
    format!("\"content\":\"{title}, please\"")
}

pub(in crate::sessions::tests) fn done_in(pause: u64) -> Reply {
    Reply::answer(&["Seen ", "all ", "of it"]).slowly(Duration::from_millis(pause))
}

pub(in crate::sessions::tests) fn slowly() -> Reply {
    Reply::answer(&["word "; 400]).slowly(Duration::from_millis(10))
}

pub(in crate::sessions::tests) fn cards(messages: &[(Role, Vec<Block>)]) -> Vec<Subagent> {
    let blocks = messages.iter().flat_map(|(_, blocks)| blocks);
    let cards = blocks.filter_map(|block| match block {
        Block::Agent(agent) => Some(agent.clone()),
        _ => None,
    });
    cards.collect()
}

impl Work {
    pub(in crate::sessions::tests) fn helper(&self) -> SessionSummary {
        self.app.wait_for(|event| match event {
            ServerEvent::Sessions(list) => list.into_iter().find(|s| s.parent.is_some()),
            _ => None,
        })
    }

    pub(in crate::sessions::tests) fn is_now(&self, session: SessionId, wanted: Activity) {
        self.app.wait_for(|event| match event {
            ServerEvent::ActivityChanged {
                session: id,
                activity,
            } => (id == session && activity == wanted).then_some(()),
            _ => None,
        });
    }

    pub(in crate::sessions::tests) fn files(&self) -> usize {
        fs::read_dir(self.folder.path().join("data/sessions"))
            .unwrap()
            .count()
    }

    fn requests_of(&self, session: SessionId) -> u32 {
        self.app.ask(ClientRequest::OpenSession(session));
        self.app.wait_for(|event| match event {
            ServerEvent::SessionOpened { details, .. } => {
                Some(details.spent.iter().map(|on| on.spent.requests).sum())
            }
            _ => None,
        })
    }
}
