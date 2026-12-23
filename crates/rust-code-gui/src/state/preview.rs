use std::collections::HashMap;

use common::{MessageId, ProcessId, SessionId};

use crate::state::site::Site;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct PlanId {
    pub message: MessageId,
    pub block: usize,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum PreviewKind {
    Changes,
    File(String),
    Plan(PlanId),
    Process(ProcessId),
    Agent(SessionId),
    Agents,
    Site,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct PreviewTab {
    pub session: SessionId,
    pub kind: PreviewKind,
}

impl PreviewTab {
    fn gives_way_to(&self, new: &Self) -> bool {
        let plans = (&self.kind, &new.kind);
        let another_plan = matches!(plans, (PreviewKind::Plan(_), PreviewKind::Plan(_)));
        self == new || (another_plan && self.session == new.session)
    }
}

pub struct PreviewState {
    pub open: bool,
    pub tabs: Vec<PreviewTab>,
    pub active: Option<PreviewTab>,
    pub width: f32,
    pub sites: HashMap<SessionId, Site>,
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
        if tab.kind == PreviewKind::Site {
            let new = || Site {
                choose_typed: true,
                ..Site::default()
            };
            self.sites.entry(tab.session).or_insert_with(new);
        }
        match self.tabs.iter_mut().find(|known| known.gives_way_to(&tab)) {
            Some(known) => *known = tab.clone(),
            None => self.tabs.push(tab.clone()),
        }
        self.active = Some(tab);
        self.open = true;
    }

    pub fn forget(&mut self, session: SessionId) {
        self.tabs.retain(|tab| tab.session != session);
        self.active.take_if(|tab| tab.session == session);
        self.sites.remove(&session);
    }

    pub fn close(&mut self, tab: &PreviewTab) {
        let Some(pos) = self.tabs.iter().position(|t| t == tab) else {
            return;
        };
        self.tabs.remove(pos);
        if tab.kind == PreviewKind::Site {
            self.sites.remove(&tab.session);
        }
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
