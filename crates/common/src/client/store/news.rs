use crate::client::store::PlanId;
use crate::client::store::entered_plan::entered_plan;
use crate::client::store::{Link, OpenSession, Service, Store};
use crate::{
    Activity, AskAbout, Block, FolderInfo, GitDone, PageWish, ProviderKind, ServerEvent, SessionId,
    ToolKind, ToolStatus,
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
    PlanEntered(String),
    Refused,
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
                self.agent_models = welcome.agent_models;
                self.releases = welcome.releases;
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
            ServerEvent::Providers(list) => {
                let before = std::mem::replace(&mut self.providers, list);
                if let Some(name) = entered_plan(&before, &self.providers) {
                    return Applied::PlanEntered(name);
                }
            }
            ServerEvent::Search(info) => self.search = Some(info),
            ServerEvent::Lock(lock) => self.lock = Some(lock),
            ServerEvent::AgentModels(allowed) => self.agent_models = allowed,
            ServerEvent::Releases(info) => self.releases = info,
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
                earlier,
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
                opened.earlier = (*earlier).into();
                *place = Some(opened);
                return self.plan_proposed(session);
            }
            ServerEvent::EarlierRead {
                session,
                before,
                messages,
                left,
            } => {
                if let Some(open) = self.open_mut(session) {
                    open.earlier_came(before, messages, left);
                }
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
                let changes_files = ev.may_have_changed_files();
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
