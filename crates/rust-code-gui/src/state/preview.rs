use common::{ProcessId, SessionId};

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum PreviewKind {
    Changes,
    File(String),
    Process(ProcessId),
    Agent(SessionId),
    Agents,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct PreviewTab {
    pub session: SessionId,
    pub kind: PreviewKind,
}

pub struct PreviewState {
    pub open: bool,
    pub tabs: Vec<PreviewTab>,
    pub active: Option<PreviewTab>,
    pub width: f32,
}

impl PreviewState {
    pub fn tabs_of(&self, session: SessionId) -> impl Iterator<Item = &PreviewTab> {
        self.tabs.iter().filter(move |t| t.session == session)
    }

    pub fn active_of(&self, session: SessionId) -> Option<&PreviewTab> {
        self.active
            .as_ref()
            .filter(|t| t.session == session && self.tabs.contains(t))
            .or_else(|| self.tabs_of(session).next())
    }

    pub fn agent_of(&self, session: SessionId) -> Option<SessionId> {
        match self.active_of(session)?.kind {
            PreviewKind::Agent(agent) if self.open => Some(agent),
            _ => None,
        }
    }

    pub fn show(&mut self, tab: PreviewTab) {
        if !self.tabs.contains(&tab) {
            self.tabs.push(tab.clone());
        }
        self.active = Some(tab);
        self.open = true;
    }

    pub fn forget(&mut self, session: SessionId) {
        self.tabs.retain(|tab| tab.session != session);
        self.active.take_if(|tab| tab.session == session);
    }

    pub fn close(&mut self, tab: &PreviewTab) {
        let Some(pos) = self.tabs.iter().position(|t| t == tab) else {
            return;
        };
        self.tabs.remove(pos);
        if self.active.as_ref() == Some(tab) {
            let same: Vec<_> = self
                .tabs
                .iter()
                .filter(|t| t.session == tab.session)
                .collect();
            self.active = same
                .iter()
                .find(|t| self.tabs.iter().position(|x| x == **t) >= Some(pos))
                .or(same.last())
                .map(|t| (*t).clone());
        }
        if self.tabs_of(tab.session).next().is_none() {
            self.open = false;
        }
    }
}
