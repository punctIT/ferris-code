use common::{
    Activity, Block, FileChange, Message, MessageId, Process, ProcessId, ProcessStatus, Role,
    SessionDetails, SessionId, SessionKind, SessionSummary, Workspace,
};

use crate::mock::world::MockSession;

pub(super) fn ws(folder: &str) -> Option<Workspace> {
    Some(Workspace {
        folder: format!("~/projects/{folder}"),
        branch: Some("main".into()),
    })
}

pub(super) fn text(s: &str) -> Block {
    Block::Text(s.into())
}

pub(super) struct Ids(pub(super) u64);

impl Ids {
    fn next(&mut self) -> u64 {
        self.0 += 1;
        self.0
    }
}

pub(super) struct Spec {
    kind: SessionKind,
    title: &'static str,
    pub(super) pinned: bool,
    pub(super) activity: Activity,
    pub(super) workspace: Option<Workspace>,
    pub(super) messages: Vec<(Role, Vec<Block>)>,
    pub(super) changes: Vec<(&'static str, u32)>,
    pub(super) context: f32,
    pub(super) processes: Vec<(&'static str, ProcessStatus, u64, &'static [&'static str])>,
}

impl Spec {
    pub(super) fn new(kind: SessionKind, title: &'static str) -> Self {
        Self {
            kind,
            title,
            pinned: false,
            activity: Activity::Idle,
            workspace: None,
            messages: Vec::new(),
            changes: Vec::new(),
            context: 0.12,
            processes: Vec::new(),
        }
    }

    pub(super) fn build(self, ids: &mut Ids) -> MockSession {
        let id = SessionId(ids.next());
        MockSession {
            summary: SessionSummary {
                id,
                kind: self.kind,
                title: self.title.into(),
                pinned: self.pinned,
                activity: self.activity,
                workspace: self.workspace,
            },
            messages: self
                .messages
                .into_iter()
                .map(|(role, blocks)| Message {
                    id: MessageId(ids.next()),
                    role,
                    blocks,
                })
                .collect(),
            details: SessionDetails {
                environment: "local".into(),
                providers_connected: 0,
                context_used: self.context,
                changes: self
                    .changes
                    .into_iter()
                    .map(|(path, added)| FileChange {
                        path: path.into(),
                        added,
                        removed: 0,
                    })
                    .collect(),
                processes: self
                    .processes
                    .into_iter()
                    .map(|(command, status, elapsed_secs, output)| Process {
                        id: ProcessId(ids.next()),
                        command: command.into(),
                        status,
                        elapsed_secs,
                        output: output.iter().map(|l| (*l).to_owned()).collect(),
                    })
                    .collect(),
            },
            on_open: None,
        }
    }
}
