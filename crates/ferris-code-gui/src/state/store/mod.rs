mod open_session;
mod reader;

use std::collections::HashMap;

use common::{
    Activity, AskAbout, Block, Choice, CommandLock, DesignInfo, FileView, FolderInfo, GitDone,
    GitState, McpServer, ModelInfo, NoFile, PageWish, Prompts, ProviderInfo, ProviderKind,
    ProviderUsage, SearchInfo, ServerEvent, SessionId, SessionKind, SessionSummary, ToolKind,
    ToolStatus, WorkspaceInfo,
};

use crate::state::PlanId;

pub use open_session::OpenSession;
pub use reader::Reader;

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
    pub workspaces: Option<Vec<WorkspaceInfo>>,
    pub models: Vec<ModelInfo>,
    pub providers: Vec<ProviderInfo>,
    pub search: Option<SearchInfo>,
    pub lock: Option<CommandLock>,
    pub usage: Option<Vec<ProviderUsage>>,
    pub open: Option<OpenSession>,
    pub agent: Option<OpenSession>,
    pub error: Option<String>,
    pub files: HashMap<(SessionId, String), Result<FileView, NoFile>>,
    pub designs: HashMap<SessionId, Vec<DesignInfo>>,
    pub git: HashMap<String, Result<Option<GitState>, String>>,
    prompts: HashMap<Option<String>, Prompts>,
    servers: HashMap<Option<String>, Vec<McpServer>>,
}

static NO_PROMPTS: Prompts = Prompts {
    skills: Vec::new(),
    agents: Vec::new(),
};

pub enum Applied {
    Nothing,
    FilesChanged(SessionId),
    FileChanged(String),
    DesignsRead(SessionId),
    Connected,
    FolderRead(FolderInfo),
    GitDone {
        folder: String,
        done: Result<GitDone, String>,
    },
    SessionCreated(SessionId),
    AnswerReady(SessionId),
    AnswerNeeded(SessionId),
    PlanProposed {
        session: SessionId,
        plan: PlanId,
    },
    PageWanted(SessionId, PageWish),
    PageShown {
        session: SessionId,
        address: String,
    },
    AsideStarted {
        session: SessionId,
        aside: SessionId,
    },
    SessionDeleted(SessionId),
    OwnProviderSaved(ProviderKind),
    OwnProviderRefused(String),
    McpServerSaved(String),
    McpServerRefused(String),
    SignInPage(String),
    Refused,
}

fn changes_files(event: &ServerEvent) -> bool {
    let ServerEvent::BlockUpdated { block, .. } = event else {
        return false;
    };
    let Block::Tool(call) = block else {
        return false;
    };
    match call.kind {
        ToolKind::Write | ToolKind::Edit => call.status == ToolStatus::Passed,
        ToolKind::Command => matches!(call.status, ToolStatus::Passed | ToolStatus::Failed),
        _ => false,
    }
}

fn shown_page(event: &ServerEvent) -> Option<String> {
    let block = match event {
        ServerEvent::BlockAdded { block, .. } | ServerEvent::BlockUpdated { block, .. } => block,
        _ => return None,
    };
    match block {
        Block::Tool(call) if call.kind == ToolKind::Show && call.status == ToolStatus::Passed => {
            Some(call.target.clone())
        }
        _ => None,
    }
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
        for open in self.open.iter_mut().chain(&mut self.agent) {
            open.lose_service(now);
        }
        self.servers.clear();
    }

    pub fn session(&self, id: SessionId) -> Option<&SessionSummary> {
        self.sessions.iter().find(|s| s.id == id)
    }

    pub fn choose(&mut self, id: SessionId, choice: &Choice) {
        let known = self.sessions.iter_mut().filter(|s| s.id == id);
        let open = self.open.iter_mut().map(|open| &mut open.summary);
        for summary in known.chain(open.filter(|summary| summary.id == id)) {
            summary.choice = Some(choice.clone());
        }
    }

    pub fn sessions_of(&self, kind: SessionKind) -> impl Iterator<Item = &SessionSummary> {
        self.conversations().filter(move |s| s.kind == kind)
    }

    pub fn conversations(&self) -> impl Iterator<Item = &SessionSummary> {
        self.sessions.iter().filter(|s| s.parent.is_none())
    }

    pub fn asides(&self, id: SessionId) -> Vec<&SessionSummary> {
        let all = self.sessions.iter();
        let mut asides: Vec<_> = all.filter(|s| s.aside && s.parent == Some(id)).collect();
        asides.sort_by_key(|aside| std::cmp::Reverse(aside.id.0));
        asides
    }

    pub fn provider(&self, kind: ProviderKind) -> Option<&ProviderInfo> {
        self.providers.iter().find(|p| p.kind == kind)
    }

    pub fn usage_of(&self, kind: ProviderKind) -> Option<&ProviderUsage> {
        self.usage
            .iter()
            .flatten()
            .find(|used| used.provider == kind)
    }

    pub fn model(&self, id: &str) -> Option<&ModelInfo> {
        self.models.iter().find(|m| m.id == id)
    }

    pub fn designs(&self, session: SessionId) -> &[DesignInfo] {
        self.designs.get(&session).map_or(&[], Vec::as_slice)
    }

    pub fn file(&self, session: SessionId, path: &str) -> Option<&Result<FileView, NoFile>> {
        self.files.get(&(session, path.to_owned()))
    }

    pub fn prompts(&self, folder: Option<&str>) -> &Prompts {
        let known = self.prompts.get(&folder.map(str::to_owned));
        known.unwrap_or(&NO_PROMPTS)
    }

    pub fn servers(&self, folder: Option<&str>) -> &[McpServer] {
        let known = self.servers.get(&folder.map(str::to_owned));
        known.map_or(&[], Vec::as_slice)
    }

    pub fn open_id(&self) -> Option<SessionId> {
        self.open.as_ref().map(|o| o.summary.id)
    }

    pub fn opened(&self, id: SessionId) -> Option<&OpenSession> {
        let mut opened = self.open.iter().chain(&self.agent);
        opened.find(|open| open.summary.id == id)
    }

    fn open_mut(&mut self, id: SessionId) -> Option<&mut OpenSession> {
        let mut opened = self.open.iter_mut().chain(&mut self.agent);
        opened.find(|open| open.summary.id == id)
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
                self.search = Some(welcome.search);
                self.lock = Some(welcome.lock);
                return Applied::Connected;
            }
            ServerEvent::FolderRead(info) => return Applied::FolderRead(info),
            ServerEvent::WorkspacesRead(list) => self.workspaces = Some(list),
            ServerEvent::GitRead { folder, state } => {
                self.git.insert(folder, state);
            }
            ServerEvent::GitDone { folder, done } => return Applied::GitDone { folder, done },
            ServerEvent::PageWanted { session, wish } => return Applied::PageWanted(session, wish),
            ServerEvent::UsageRead(usage) => self.usage = Some(usage),
            ServerEvent::Sessions(list) => self.sessions = list,
            ServerEvent::Models {
                models,
                default_model,
            } => {
                self.models = models;
                self.default_model = default_model;
            }
            ServerEvent::Providers(list) => self.providers = list,
            ServerEvent::Search(info) => self.search = Some(info),
            ServerEvent::Lock(lock) => self.lock = Some(lock),
            ServerEvent::SessionCreated(summary) => {
                let id = summary.id;
                self.sessions.insert(0, summary);
                return Applied::SessionCreated(id);
            }
            ServerEvent::AsideStarted { session, aside } => {
                return Applied::AsideStarted { session, aside };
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
                for opened in [&mut self.open, &mut self.agent] {
                    opened.take_if(|open| open.summary.id == id);
                }
                return Applied::SessionDeleted(id);
            }
            ServerEvent::SessionOpened {
                summary,
                messages,
                details,
                team,
                asks,
                waiting,
                busy,
            } => {
                let session = summary.id;
                let place = match summary.parent {
                    Some(_) => &mut self.agent,
                    None => &mut self.open,
                };
                let mut opened = OpenSession::new(summary, messages, details, asks, busy, now);
                (opened.waiting, opened.team) = (waiting, team);
                *place = Some(opened);
                return self.plan_proposed(session);
            }
            ServerEvent::ActivityChanged { session, activity } => {
                return self.activity_changed(session, activity, now);
            }
            ServerEvent::PromptsRead { folder, prompts } => {
                self.prompts.insert(folder, prompts);
            }
            ServerEvent::McpServers { folder, servers } => {
                self.servers.insert(folder, servers);
            }
            ServerEvent::SignInPage(page) => return Applied::SignInPage(page),
            ServerEvent::OwnProviderSaved(kind) => return Applied::OwnProviderSaved(kind),
            ServerEvent::OwnProviderRefused(why) => return Applied::OwnProviderRefused(why),
            ServerEvent::McpServerSaved(name) => return Applied::McpServerSaved(name),
            ServerEvent::McpServerRefused(why) => return Applied::McpServerRefused(why),
            ServerEvent::DesignsRead { session, designs } => {
                self.designs.insert(session, designs);
                return Applied::DesignsRead(session);
            }
            ServerEvent::FileRead {
                session,
                path,
                file,
            } => {
                let now = file.as_ref().ok().map(|file| file.version);
                let before = self.files.insert((session, path), file);
                let before = before.and_then(Result::ok);
                if let Some(before) = before.filter(|before| now != Some(before.version)) {
                    return Applied::FileChanged(before.place);
                }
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
            | ServerEvent::WaitingChanged { session, .. }
            | ServerEvent::LetterWritten { session, .. }
            | ServerEvent::TeamTasksChanged { session, .. }
            | ServerEvent::ProcessUpdated { session, .. } => {
                let proposes = matches!(&ev, ServerEvent::AskOpened { ask, .. } if ask.about == AskAbout::Plan);
                let page = shown_page(&ev);
                let changes_files = changes_files(&ev);
                if let Some(open) = self.open_mut(session) {
                    open.hear(ev, now);
                }
                if proposes {
                    return self.plan_proposed(session);
                }
                let open = self.open.as_ref().map(|open| open.summary.id);
                if let Some(address) = page.filter(|_| open == Some(session)) {
                    return Applied::PageShown { session, address };
                }
                if let Some(open) = open.filter(|_| changes_files) {
                    return Applied::FilesChanged(open);
                }
            }
        }
        Applied::Nothing
    }

    fn plan_proposed(&self, session: SessionId) -> Applied {
        let open = self.open.as_ref().filter(|open| open.summary.id == session);
        match open.and_then(OpenSession::plan_to_approve) {
            Some(plan) => Applied::PlanProposed { session, plan },
            None => Applied::Nothing,
        }
    }

    fn activity_changed(&mut self, session: SessionId, activity: Activity, now: f64) -> Applied {
        let known = self.sessions.iter_mut().find(|s| s.id == session);
        let helper = known.as_ref().is_some_and(|s| s.parent.is_some());
        let before = known.map(|s| std::mem::replace(&mut s.activity, activity));
        if let Some(open) = self.open_mut(session) {
            open.is_now(activity, now);
        }
        match activity {
            _ if helper || before.is_none_or(|before| before == activity) => Applied::Nothing,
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
        Ask, AskId, BusyFor, Correspondent, FileChange, Letter, Message, MessageId, Process,
        ProcessId, Question, Role, SessionDetails, Subagent, SubagentKind, SubagentState, Thoughts,
        ToolCall, ToolOutput, WaitingId, WaitingMessage,
    };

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

    #[test]
    fn streams_text_into_the_last_block() {
        let mut store = Store::default();
        store.apply(
            ServerEvent::SessionOpened {
                summary: summary(1),
                messages: vec![],
                details: SessionDetails::default(),
                team: Box::default(),
                asks: vec![],
                waiting: vec![],
                busy: BusyFor::default(),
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
        let thoughts = |text: &str| {
            Block::Thoughts(Thoughts {
                text: text.into(),
                seconds: None,
            })
        };
        let (session, message) = (SessionId(1), MessageId(7));
        store.apply(
            ServerEvent::BlockAdded {
                session,
                message,
                block: thoughts("First"),
            },
            0.0,
        );
        store.apply(
            ServerEvent::TextDelta {
                session,
                message,
                text: ", then".into(),
            },
            0.0,
        );
        let open = store.open.as_ref().unwrap();
        assert_eq!(open.messages[0].blocks[1], thoughts("First, then"));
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
            team: Box::default(),
            asks: vec![],
            waiting: vec![],
            busy: BusyFor::default(),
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
                team: Box::default(),
                asks: vec![],
                waiting: vec![],
                busy: BusyFor::default(),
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
    fn coming_back_to_a_session_keeps_its_time() {
        let mut store = Store::default();
        let mut busy = summary(1);
        busy.activity = Activity::LimitReached { seconds: 30 };
        let event = ServerEvent::SessionOpened {
            summary: busy,
            messages: vec![],
            details: SessionDetails::default(),
            team: Box::default(),
            asks: vec![],
            waiting: vec![],
            busy: BusyFor {
                seconds: 75,
                in_this_activity: 12,
            },
        };
        store.apply(event, 100.0);
        let open = store.open.as_ref().unwrap();
        assert_eq!(open.busy_since, Some(25.0));
        assert_eq!(open.seconds_to_wait(103.0), Some(15));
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

    #[test]
    fn an_agent_is_neither_listed_nor_announced() {
        let mut store = Store::default();
        let mut agent = summary(2);
        agent.parent = Some(SessionId(1));
        store.sessions = vec![summary(1), agent];
        let listed: Vec<SessionId> = store.sessions_of(SessionKind::Code).map(|s| s.id).collect();
        assert_eq!(listed, [SessionId(1)]);
        for (id, announced) in [(1, true), (2, false)] {
            let asks = ServerEvent::ActivityChanged {
                session: SessionId(id),
                activity: Activity::NeedsInput,
            };
            let applied = store.apply(asks, 0.0);
            assert_eq!(matches!(applied, Applied::AnswerNeeded(_)), announced);
        }
    }

    #[test]
    fn the_conversation_of_an_agent_is_open_next_to_the_main_one() {
        let mut store = Store::default();
        opened(&mut store, vec![]);
        let mut agent = summary(5);
        agent.parent = Some(SessionId(1));
        store.sessions.push(agent.clone());
        let event = ServerEvent::SessionOpened {
            summary: agent,
            messages: vec![],
            details: SessionDetails::default(),
            team: Box::default(),
            asks: vec![],
            waiting: vec![],
            busy: BusyFor::default(),
        };
        store.apply(event, 0.0);
        assert_eq!(store.open_id(), Some(SessionId(1)));
        for session in [1, 5] {
            let message = Message {
                id: MessageId(session),
                role: Role::Assistant,
                blocks: vec![],
            };
            let session = SessionId(session);
            store.apply(ServerEvent::MessageStarted { session, message }, 0.0);
        }
        let talk = store.agent.as_ref().unwrap();
        assert_eq!((talk.summary.id, talk.messages.len()), (SessionId(5), 1));
        assert_eq!(store.open.as_ref().unwrap().messages.len(), 1);
        store.apply(ServerEvent::SessionDeleted(SessionId(5)), 0.0);
        assert!(store.agent.is_none() && store.open.is_some());
    }

    #[test]
    fn the_newest_side_chat_comes_first() {
        let mut store = Store::default();
        let child = |id, parent, aside| SessionSummary {
            parent: Some(SessionId(parent)),
            aside,
            ..summary(id)
        };
        store.sessions = vec![
            child(2, 1, true),
            summary(1),
            child(3, 1, false),
            child(4, 1, true),
            child(6, 5, true),
        ];
        let asides = store.asides(SessionId(1));
        let asides: Vec<u64> = asides.iter().map(|aside| aside.id.0).collect();
        assert_eq!(asides, [4, 2]);
        assert_eq!(store.conversations().count(), 1);
    }

    #[test]
    fn agents_at_work_come_first_then_the_newest() {
        let agent = |id, state| {
            Block::Agent(Subagent {
                session: SessionId(id),
                kind: SubagentKind::Explore,
                title: "Look".into(),
                model: None,
                state,
                doing: None,
                steps: 0,
                seconds: 0,
            })
        };
        let (done, going) = (SubagentState::Done, SubagentState::Working);
        let answer = |id, blocks| Message {
            id: MessageId(id),
            role: Role::Assistant,
            blocks,
        };
        let mut store = Store::default();
        opened(&mut store, vec![]);
        let open = store.open.as_mut().unwrap();
        open.messages = vec![
            answer(1, vec![agent(2, done), agent(3, done)]),
            answer(4, vec![agent(5, done), agent(6, going), agent(7, going)]),
        ];
        let order: Vec<u64> = open.agents().iter().map(|agent| agent.session.0).collect();
        assert_eq!(order, [6, 7, 5, 3, 2]);
        assert_eq!(open.agent(SessionId(3)).unwrap().state, done);
        assert_eq!(open.agent(SessionId(9)), None);
    }

    fn opened(store: &mut Store, asks: Vec<Ask>) {
        store.sessions = vec![summary(1), summary(2)];
        let event = ServerEvent::SessionOpened {
            summary: summary(1),
            messages: vec![],
            details: SessionDetails::default(),
            team: Box::default(),
            asks,
            waiting: vec![],
            busy: BusyFor::default(),
        };
        store.apply(event, 0.0);
    }

    #[test]
    fn messages_wait_until_the_agent_reads_them() {
        let mut store = Store::default();
        opened(&mut store, vec![]);
        let waiting = vec![WaitingMessage {
            id: WaitingId(4),
            text: "Be brief".into(),
            pictures: Vec::new(),
            now: false,
        }];
        let session = SessionId(1);
        store.apply(ServerEvent::WaitingChanged { session, waiting }, 0.0);
        let open = store.open.as_ref().unwrap();
        assert_eq!(open.waiting(WaitingId(4)).unwrap().text, "Be brief");
        assert_eq!(open.waiting(WaitingId(5)), None);
        let waiting = vec![];
        store.apply(ServerEvent::WaitingChanged { session, waiting }, 0.0);
        assert!(store.open.as_ref().unwrap().waiting.is_empty());
    }

    #[test]
    fn letters_stay_with_the_chat_of_their_team() {
        let mut store = Store::default();
        opened(&mut store, vec![]);
        let written = |session| ServerEvent::LetterWritten {
            session: SessionId(session),
            letter: Letter {
                from: Correspondent::Agent("Test it".into()),
                to: Correspondent::Agent("Write it".into()),
                text: format!("From chat {session}"),
            },
        };
        store.apply(written(2), 0.0);
        store.apply(written(1), 0.0);
        let letters = &store.open.as_ref().unwrap().team.letters;
        assert_eq!(letters.len(), 1);
        assert_eq!(letters[0].text, "From chat 1");
        assert!(store.opened(SessionId(1)).is_some());
        assert!(store.opened(SessionId(2)).is_none());
    }

    #[test]
    fn questions_come_and_go() {
        let ask = |id| Ask {
            id: AskId(id),
            about: AskAbout::Question(Question {
                text: "Which one?".into(),
                options: vec![],
            }),
            from: None,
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
    fn a_plan_is_shown_when_it_asks_for_a_yes() {
        let plan = |status| {
            Block::Tool(ToolCall {
                kind: ToolKind::Plan,
                target: "Go back".into(),
                status,
                note: None,
                output: ToolOutput::Markdown("# Go back".into()),
            })
        };
        let messages = vec![Message {
            id: MessageId(7),
            role: Role::Assistant,
            blocks: vec![
                plan(ToolStatus::Denied),
                Block::Text("Smaller, then.".into()),
                plan(ToolStatus::Waiting),
            ],
        }];
        let ask = Ask {
            id: AskId(1),
            about: AskAbout::Plan,
            from: None,
        };
        let session = SessionId(1);
        let shown = |applied: Applied| match applied {
            Applied::PlanProposed { session: s, plan } if s == session => Some(plan),
            _ => None,
        };
        let newest = PlanId {
            message: MessageId(7),
            block: 2,
        };
        let mut store = Store::default();
        let mut open = |asks| {
            let event = ServerEvent::SessionOpened {
                summary: summary(1),
                messages: messages.clone(),
                details: SessionDetails::default(),
                team: Box::default(),
                asks,
                waiting: vec![],
                busy: BusyFor::default(),
            };
            shown(store.apply(event, 0.0))
        };
        assert_eq!(open(vec![ask.clone()]), Some(newest));
        assert_eq!(open(vec![]), None);
        let asked = ServerEvent::AskOpened { session, ask };
        assert_eq!(shown(store.apply(asked, 0.0)), Some(newest));
        let open = store.open.as_ref().unwrap();
        let listed: Vec<usize> = open.plans().iter().map(|plan| plan.id.block).collect();
        assert_eq!(listed, [2, 0]);
        assert_eq!(open.plan(newest).unwrap().text, "# Go back");
    }

    #[test]
    fn a_page_opens_when_the_agent_has_shown_it() {
        let mut store = Store::default();
        opened(&mut store, vec![]);
        let mut tell = |session, kind, status| {
            let event = ServerEvent::BlockAdded {
                session: SessionId(session),
                message: MessageId(1),
                block: Block::Tool(ToolCall {
                    kind,
                    target: "https://example.com/".into(),
                    status,
                    note: None,
                    output: ToolOutput::None,
                }),
            };
            match store.apply(event, 0.0) {
                Applied::PageShown { session, address } => Some((session.0, address)),
                _ => None,
            }
        };
        let shown = Some((1, "https://example.com/".to_owned()));
        assert_eq!(tell(1, ToolKind::Show, ToolStatus::Passed), shown);
        assert_eq!(tell(1, ToolKind::Show, ToolStatus::Waiting), None);
        assert_eq!(tell(1, ToolKind::Show, ToolStatus::Denied), None);
        assert_eq!(tell(1, ToolKind::Web, ToolStatus::Passed), None);
        assert_eq!(tell(2, ToolKind::Show, ToolStatus::Passed), None);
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

    fn ended(kind: ToolKind, status: ToolStatus) -> bool {
        changes_files(&ServerEvent::BlockUpdated {
            session: SessionId(1),
            message: MessageId(1),
            index: 0,
            block: Block::Tool(ToolCall {
                kind,
                target: "a.html".into(),
                status,
                note: None,
                output: ToolOutput::None,
            }),
        })
    }

    #[test]
    fn open_files_are_read_again_after_what_can_change_them() {
        assert!(ended(ToolKind::Edit, ToolStatus::Passed));
        assert!(ended(ToolKind::Write, ToolStatus::Passed));
        assert!(ended(ToolKind::Command, ToolStatus::Failed));
        assert!(!ended(ToolKind::Command, ToolStatus::Running));
        assert!(!ended(ToolKind::Edit, ToolStatus::Failed));
        assert!(!ended(ToolKind::Read, ToolStatus::Passed));
    }
}
