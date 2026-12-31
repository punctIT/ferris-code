mod earlier;
mod entered_plan;
mod news;
mod open_session;
mod reader;
#[cfg(test)]
mod tests;

use std::collections::HashMap;

use crate::{
    Activity, AllowedModels, Choice, CommandLock, DesignInfo, FileView, GitState, McpServer,
    MessageId, ModelInfo, NoFile, Prompts, ProviderInfo, ProviderKind, ProviderUsage, ReleaseInfo,
    SearchInfo, SessionId, SessionKind, SessionSummary, WorkspaceInfo,
};

pub use news::Applied;
pub use open_session::OpenSession;
pub use reader::Reader;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct PlanId {
    pub message: MessageId,
    pub block: usize,
}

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
    pub agent_models: AllowedModels,
    pub releases: ReleaseInfo,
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

    pub fn open_mut(&mut self, id: SessionId) -> Option<&mut OpenSession> {
        let mut opened = self.open.iter_mut().chain(&mut self.agent);
        opened.find(|open| open.summary.id == id)
    }
}
