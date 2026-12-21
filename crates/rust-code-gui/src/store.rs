use std::collections::HashMap;

use common::{
    Activity, Block, FileView, Message, MessageId, ModelInfo, Process, ProcessId, ProviderInfo,
    ProviderKind, ServerEvent, SessionDetails, SessionId, SessionKind, SessionSummary,
};

pub struct OpenSession {
    pub summary: SessionSummary,
    pub messages: Vec<Message>,
    pub details: SessionDetails,
    pub busy_since: Option<f64>,
    process_seen: HashMap<ProcessId, f64>,
}

impl OpenSession {
    pub fn is_busy(&self) -> bool {
        is_busy(self.summary.activity)
    }

    pub fn elapsed(&self, p: &Process, now: f64) -> u64 {
        let extra = match (p.status.is_running(), self.process_seen.get(&p.id)) {
            (true, Some(seen)) => (now - seen).max(0.0) as u64,
            _ => 0,
        };
        p.elapsed_secs + extra
    }

    pub fn process(&self, id: ProcessId) -> Option<&Process> {
        self.details.processes.iter().find(|p| p.id == id)
    }

    fn saw_processes(&mut self, now: f64) {
        self.process_seen = self.details.processes.iter().map(|p| (p.id, now)).collect();
    }

    fn message_mut(&mut self, id: MessageId) -> Option<&mut Message> {
        self.messages.iter_mut().rev().find(|m| m.id == id)
    }
}

pub fn is_busy(activity: Activity) -> bool {
    matches!(activity, Activity::Thinking | Activity::Working)
}

#[derive(Default)]
pub struct Store {
    pub sessions: Vec<SessionSummary>,
    pub models: Vec<ModelInfo>,
    pub providers: Vec<ProviderInfo>,
    pub open: Option<OpenSession>,
    pub error: Option<String>,
    pub files: HashMap<(SessionId, String), FileView>,
}

pub enum Applied {
    Nothing,
    SessionCreated(SessionId),
}

impl Store {
    pub fn session(&self, id: SessionId) -> Option<&SessionSummary> {
        self.sessions.iter().find(|s| s.id == id)
    }

    pub fn sessions_of(&self, kind: SessionKind) -> impl Iterator<Item = &SessionSummary> {
        self.sessions.iter().filter(move |s| s.kind == kind)
    }

    pub fn provider(&self, kind: ProviderKind) -> Option<&ProviderInfo> {
        self.providers.iter().find(|p| p.kind == kind)
    }

    pub fn model(&self, id: &str) -> Option<&ModelInfo> {
        self.models.iter().find(|m| m.id == id)
    }

    pub fn file(&self, session: SessionId, path: &str) -> Option<&FileView> {
        self.files.get(&(session, path.to_owned()))
    }

    pub fn open_id(&self) -> Option<SessionId> {
        self.open.as_ref().map(|o| o.summary.id)
    }

    fn open_mut(&mut self, id: SessionId) -> Option<&mut OpenSession> {
        self.open.as_mut().filter(|o| o.summary.id == id)
    }

    pub fn apply(&mut self, ev: ServerEvent, now: f64) -> Applied {
        match ev {
            ServerEvent::Sessions(list) => self.sessions = list,
            ServerEvent::Models(list) => self.models = list,
            ServerEvent::Providers(list) => self.providers = list,
            ServerEvent::SessionCreated(summary) => {
                let id = summary.id;
                self.sessions.insert(0, summary);
                return Applied::SessionCreated(id);
            }
            ServerEvent::SessionOpened {
                summary,
                messages,
                details,
            } => {
                let busy_since = is_busy(summary.activity).then_some(now);
                let mut open = OpenSession {
                    summary,
                    messages,
                    details,
                    busy_since,
                    process_seen: HashMap::new(),
                };
                open.saw_processes(now);
                self.open = Some(open);
            }
            ServerEvent::MessageStarted { session, message } => {
                if let Some(open) = self.open_mut(session) {
                    open.messages.push(message);
                }
            }
            ServerEvent::BlockAdded {
                session,
                message,
                block,
            } => {
                if let Some(m) = self.open_mut(session).and_then(|o| o.message_mut(message)) {
                    m.blocks.push(block);
                }
            }
            ServerEvent::TextDelta {
                session,
                message,
                text,
            } => {
                if let Some(m) = self.open_mut(session).and_then(|o| o.message_mut(message)) {
                    match m.blocks.last_mut() {
                        Some(Block::Text(t)) => t.push_str(&text),
                        _ => m.blocks.push(Block::Text(text)),
                    }
                }
            }
            ServerEvent::BlockUpdated {
                session,
                message,
                index,
                block,
            } => {
                if let Some(slot) = self
                    .open_mut(session)
                    .and_then(|o| o.message_mut(message))
                    .and_then(|m| m.blocks.get_mut(index))
                {
                    *slot = block;
                }
            }
            ServerEvent::ActivityChanged { session, activity } => {
                if let Some(s) = self.sessions.iter_mut().find(|s| s.id == session) {
                    s.activity = activity;
                }
                if let Some(open) = self.open_mut(session) {
                    let was_busy = open.is_busy();
                    open.summary.activity = activity;
                    if is_busy(activity) && !was_busy {
                        open.busy_since = Some(now);
                    } else if !is_busy(activity) {
                        open.busy_since = None;
                    }
                }
            }
            ServerEvent::DetailsChanged { session, details } => {
                if let Some(open) = self.open_mut(session) {
                    open.details = details;
                    open.saw_processes(now);
                }
            }
            ServerEvent::ProcessUpdated { session, process } => {
                if let Some(open) = self.open_mut(session) {
                    open.process_seen.insert(process.id, now);
                    let list = &mut open.details.processes;
                    match list.iter_mut().find(|p| p.id == process.id) {
                        Some(slot) => *slot = process,
                        None => list.insert(0, process),
                    }
                }
            }
            ServerEvent::FileRead { session, file } => {
                self.files.insert((session, file.path.clone()), file);
            }
            ServerEvent::Error { message, .. } => self.error = Some(message),
        }
        Applied::Nothing
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use common::Role;

    fn summary(id: u64) -> SessionSummary {
        SessionSummary {
            id: SessionId(id),
            kind: SessionKind::Code,
            title: "t".into(),
            pinned: false,
            activity: Activity::Idle,
            workspace: None,
        }
    }

    #[test]
    fn streams_text_into_the_last_block() {
        let mut store = Store::default();
        store.apply(
            ServerEvent::SessionOpened {
                summary: summary(1),
                messages: vec![],
                details: SessionDetails::default(),
            },
            0.0,
        );
        let msg = Message {
            id: MessageId(7),
            role: Role::Assistant,
            blocks: vec![],
        };
        store.apply(
            ServerEvent::MessageStarted {
                session: SessionId(1),
                message: msg,
            },
            0.0,
        );
        for t in ["Hello", ", ", "world"] {
            store.apply(
                ServerEvent::TextDelta {
                    session: SessionId(1),
                    message: MessageId(7),
                    text: t.into(),
                },
                0.0,
            );
        }
        let open = store.open.as_ref().unwrap();
        assert_eq!(
            open.messages[0].blocks,
            vec![Block::Text("Hello, world".into())]
        );
    }

    #[test]
    fn tracks_busy_time() {
        let mut store = Store::default();
        store.sessions.push(summary(1));
        store.apply(
            ServerEvent::SessionOpened {
                summary: summary(1),
                messages: vec![],
                details: SessionDetails::default(),
            },
            0.0,
        );
        let set = |store: &mut Store, activity, now| {
            store.apply(
                ServerEvent::ActivityChanged {
                    session: SessionId(1),
                    activity,
                },
                now,
            );
        };
        set(&mut store, Activity::Thinking, 5.0);
        set(&mut store, Activity::Working, 9.0);
        assert_eq!(store.open.as_ref().unwrap().busy_since, Some(5.0));
        set(&mut store, Activity::Done, 12.0);
        assert_eq!(store.open.as_ref().unwrap().busy_since, None);
        assert_eq!(store.sessions[0].activity, Activity::Done);
    }
}
