mod agents;
mod conversation;
mod earlier;
mod files;
mod sessions;

use crate::{
    Ask, AskAbout, AskId, Block, BusyFor, Correspondent, FileChange, Letter, Message, MessageId,
    Process, ProcessId, Question, Role, ServerEvent, SessionDetails, Subagent, SubagentKind,
    SubagentState, Thoughts, ToolCall, ToolKind, ToolOutput, ToolStatus, WaitingId, WaitingMessage,
};

use super::*;
use crate::client::store::PlanId;

fn summary(id: u64) -> SessionSummary {
    SessionSummary {
        id: SessionId(id),
        kind: SessionKind::Code,
        title: "t".into(),
        pinned: false,
        activity: Activity::Idle,
        workspace: None,
        parent: None,
        aside: false,
        choice: None,
    }
}

fn opened(store: &mut Store, asks: Vec<Ask>) {
    store.sessions = vec![summary(1), summary(2)];
    let event = ServerEvent::SessionOpened {
        summary: summary(1),
        messages: vec![],
        earlier: Box::default(),
        details: SessionDetails::default(),
        team: Box::default(),
        asks,
        waiting: vec![],
        busy: BusyFor::default(),
    };
    store.apply(event, 0.0);
}
