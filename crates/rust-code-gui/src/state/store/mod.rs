mod open_session;

use std::collections::HashMap;

use common::{
    Activity, FileView, FolderInfo, ModelInfo, ProviderInfo, ProviderKind, ProviderUsage,
    ServerEvent, SessionId, SessionKind, SessionSummary, SkillInfo,
};

pub use open_session::OpenSession;

fn settle(activity: &mut Activity) {
    if activity.is_busy() {
        *activity = Activity::Idle;
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Link {
    #[default]
    Searching,
    Incompatible,
    Online,
    Lost,
}

pub struct Service {
    pub version: String,
    pub about: String,
}

#[derive(Default)]
pub struct Store {
    pub link: Link,
    pub link_since: f64,
    pub recovered: bool,
    pub service: Option<Service>,
    pub default_model: String,
    pub sessions: Vec<SessionSummary>,
    pub models: Vec<ModelInfo>,
    pub providers: Vec<ProviderInfo>,
    pub usage: Option<Vec<ProviderUsage>>,
    pub open: Option<OpenSession>,
    pub error: Option<String>,
    pub files: HashMap<(SessionId, String), FileView>,
    skills: HashMap<Option<String>, Vec<SkillInfo>>,
}

pub enum Applied {
    Nothing,
    FilesChanged(SessionId),
    Connected,
    ModelsChanged,
    FolderRead(FolderInfo),
    SessionCreated(SessionId),
    AnswerReady(SessionId),
    AnswerNeeded(SessionId),
    SessionDeleted(SessionId),
    Refused,
}

impl Store {
    pub fn online(&self) -> bool {
        self.link == Link::Online
    }

    pub fn ready(&self) -> bool {
        self.service.is_some()
    }

    pub fn set_link(&mut self, link: Link, now: f64) {
        if self.link != link {
            self.recovered = self.link == Link::Lost && link == Link::Online;
            self.link = link;
            self.link_since = now;
        }
    }

    pub fn lose_service(&mut self, now: f64) {
        self.set_link(Link::Lost, now);
        for s in &mut self.sessions {
            settle(&mut s.activity);
        }
        if let Some(open) = &mut self.open {
            open.lose_service(now);
        }
    }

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

    pub fn skills(&self, folder: Option<&str>) -> &[SkillInfo] {
        let known = self.skills.get(&folder.map(str::to_owned));
        known.map_or(&[], Vec::as_slice)
    }

    pub fn open_id(&self) -> Option<SessionId> {
        self.open.as_ref().map(|o| o.summary.id)
    }

    fn open_mut(&mut self, id: SessionId) -> Option<&mut OpenSession> {
        self.open.as_mut().filter(|o| o.summary.id == id)
    }

    pub fn apply(&mut self, ev: ServerEvent, now: f64) -> Applied {
        match ev {
            ServerEvent::Welcome(welcome) => {
                self.set_link(Link::Online, now);
                self.service = Some(Service {
                    version: welcome.version,
                    about: welcome.about,
                });
                self.sessions = welcome.sessions;
                self.models = welcome.models;
                self.default_model = welcome.default_model;
                self.providers = welcome.providers;
                return Applied::Connected;
            }
            ServerEvent::FolderRead(info) => return Applied::FolderRead(info),
            ServerEvent::UsageRead(usage) => self.usage = Some(usage),
            ServerEvent::Sessions(list) => self.sessions = list,
            ServerEvent::Models {
                models,
                default_model,
            } => {
                self.models = models;
                self.default_model = default_model;
                return Applied::ModelsChanged;
            }
            ServerEvent::Providers(list) => self.providers = list,
            ServerEvent::SessionCreated(summary) => {
                let id = summary.id;
                self.sessions.insert(0, summary);
                return Applied::SessionCreated(id);
            }
            ServerEvent::SessionChanged(summary) => {
                if let Some(open) = self.open_mut(summary.id) {
                    open.summary = summary.clone();
                }
                if let Some(known) = self.sessions.iter_mut().find(|s| s.id == summary.id) {
                    *known = summary;
                }
            }
            ServerEvent::SessionDeleted(id) => {
                self.sessions.retain(|s| s.id != id);
                self.files.retain(|(session, _), _| *session != id);
                self.open.take_if(|open| open.summary.id == id);
                return Applied::SessionDeleted(id);
            }
            ServerEvent::SessionOpened {
                summary,
                messages,
                details,
                asks,
            } => self.open = Some(OpenSession::new(summary, messages, details, asks, now)),
            ServerEvent::ActivityChanged { session, activity } => {
                return self.activity_changed(session, activity, now);
            }
            ServerEvent::SkillsRead { folder, skills } => {
                self.skills.insert(folder, skills);
            }
            ServerEvent::FileRead { session, file } => {
                self.files.insert((session, file.path.clone()), file);
            }
            ServerEvent::Error { session, message } => {
                self.error = Some(message);
                if session.is_none() {
                    return Applied::Refused;
                }
            }
            ServerEvent::DetailsChanged { session, details } => {
                if let Some(open) = self.open_mut(session)
                    && open.has_new_details(details, now)
                {
                    return Applied::FilesChanged(session);
                }
            }
            ServerEvent::MessageStarted { session, .. }
            | ServerEvent::MessageChanged { session, .. }
            | ServerEvent::MessageRemoved { session, .. }
            | ServerEvent::BlockAdded { session, .. }
            | ServerEvent::BlockUpdated { session, .. }
            | ServerEvent::TextDelta { session, .. }
            | ServerEvent::AskOpened { session, .. }
            | ServerEvent::AskClosed { session, .. }
            | ServerEvent::ProcessUpdated { session, .. } => {
                if let Some(open) = self.open_mut(session) {
                    open.hear(ev, now);
                }
            }
        }
        Applied::Nothing
    }

    fn activity_changed(&mut self, session: SessionId, activity: Activity, now: f64) -> Applied {
        let known = self.sessions.iter_mut().find(|s| s.id == session);
        let before = known.map(|s| std::mem::replace(&mut s.activity, activity));
        if let Some(open) = self.open_mut(session) {
            open.is_now(activity, now);
        }
        match activity {
            _ if before.is_none_or(|before| before == activity) => Applied::Nothing,
            Activity::Done => Applied::AnswerReady(session),
            Activity::NeedsInput => Applied::AnswerNeeded(session),
            _ => Applied::Nothing,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use common::{
        Ask, AskAbout, AskId, Block, FileChange, Message, MessageId, Process, ProcessId, Question,
        Role, SessionDetails,
    };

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
                asks: vec![],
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
    fn nothing_keeps_running_after_the_service_is_lost() {
        let mut store = Store::default();
        let mut busy = summary(1);
        busy.activity = Activity::Working;
        store.sessions.push(busy.clone());
        let process = Process {
            id: ProcessId(5),
            command: "cargo watch".into(),
            status: common::ProcessStatus::Running,
            elapsed_secs: 10,
            output: vec![],
        };
        let opened = ServerEvent::SessionOpened {
            summary: busy,
            messages: vec![],
            details: SessionDetails {
                processes: vec![process],
                ..Default::default()
            },
            asks: vec![],
        };
        store.apply(opened, 1.0);
        store.lose_service(4.0);
        let open = store.open.as_ref().unwrap();
        assert!(!open.is_busy() && !store.sessions[0].activity.is_busy());
        assert_eq!(open.elapsed(&open.details.processes[0], 60.0), 13);
        assert!(!store.online());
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
                asks: vec![],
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
        let limit = Activity::LimitReached { seconds: 30 };
        set(&mut store, limit, 10.0);
        let open = store.open.as_ref().unwrap();
        assert_eq!(open.busy_since, Some(5.0));
        assert_eq!(open.seconds_to_wait(14.5), Some(26));
        assert_eq!(open.seconds_to_wait(90.0), Some(0));
        set(&mut store, Activity::Done, 12.0);
        assert_eq!(store.open.as_ref().unwrap().busy_since, None);
        assert_eq!(store.sessions[0].activity, Activity::Done);
    }

    #[test]
    fn an_answer_is_ready_once_for_each_prompt() {
        let mut store = Store::default();
        store.sessions.push(summary(1));
        let mut ready = |id, activity| {
            let session = SessionId(id);
            let event = ServerEvent::ActivityChanged { session, activity };
            matches!(store.apply(event, 0.0), Applied::AnswerReady(s) if s == session)
        };
        assert!(!ready(1, Activity::Thinking));
        assert!(!ready(1, Activity::Working));
        assert!(ready(1, Activity::Done));
        assert!(!ready(1, Activity::Done));
        assert!(!ready(1, Activity::Working));
        assert!(!ready(1, Activity::Idle));
        assert!(!ready(2, Activity::Done));
    }

    fn opened(store: &mut Store, asks: Vec<Ask>) {
        store.sessions = vec![summary(1), summary(2)];
        let event = ServerEvent::SessionOpened {
            summary: summary(1),
            messages: vec![],
            details: SessionDetails::default(),
            asks,
        };
        store.apply(event, 0.0);
    }

    #[test]
    fn questions_come_and_go() {
        let ask = |id| Ask {
            id: AskId(id),
            about: AskAbout::Question(Question {
                text: "Which one?".into(),
                options: vec![],
            }),
        };
        let mut store = Store::default();
        opened(&mut store, vec![ask(1)]);
        let session = SessionId(1);
        store.apply(
            ServerEvent::AskOpened {
                session,
                ask: ask(2),
            },
            0.0,
        );
        store.apply(
            ServerEvent::AskClosed {
                session,
                ask: AskId(1),
            },
            0.0,
        );
        assert_eq!(store.open.as_ref().unwrap().asks, [ask(2)]);
        store.lose_service(1.0);
        assert!(store.open.as_ref().unwrap().asks.is_empty());
    }

    #[test]
    fn changed_files_are_noticed_only_when_they_change() {
        let mut store = Store::default();
        opened(&mut store, vec![]);
        let mut tell = |session, added| {
            let changes = vec![FileChange {
                path: "src/main.rs".into(),
                added,
                removed: 0,
            }];
            let details = SessionDetails {
                changes,
                ..SessionDetails::default()
            };
            let session = SessionId(session);
            let event = ServerEvent::DetailsChanged { session, details };
            matches!(store.apply(event, 0.0), Applied::FilesChanged(s) if s == session)
        };
        assert!(tell(1, 1));
        assert!(!tell(1, 1));
        assert!(tell(1, 2));
        assert!(!tell(2, 9));
    }

    #[test]
    fn a_session_changes_and_disappears_everywhere() {
        let mut store = Store::default();
        opened(&mut store, vec![]);
        let renamed = SessionSummary {
            title: "New name".into(),
            pinned: true,
            ..summary(1)
        };
        store.apply(ServerEvent::SessionChanged(renamed.clone()), 0.0);
        assert_eq!(store.session(SessionId(1)), Some(&renamed));
        assert_eq!(store.open.as_ref().unwrap().summary, renamed);
        let answer = store.apply(ServerEvent::SessionDeleted(SessionId(1)), 0.0);
        assert!(matches!(answer, Applied::SessionDeleted(SessionId(1))));
        assert!(store.open.is_none() && store.sessions.len() == 1);
    }
}
