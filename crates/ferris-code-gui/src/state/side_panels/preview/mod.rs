pub(in crate::state) mod git;
pub mod line_notes;
pub mod site;

use std::collections::{HashMap, HashSet};

use common::{MessageId, ProcessId, SessionId};

use crate::state::side_panels::preview::line_notes::LineNotes;
use crate::state::side_panels::preview::site::Site;
use crate::state::side_panels::studio::Board;
use crate::state::side_panels::talks::draft::SideDraft;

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
    Team,
    Aside(SessionId),
    Git,
    Site,
    Board,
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
        let asides = matches!(plans, (PreviewKind::Aside(_), PreviewKind::Aside(_)));
        self == new || ((another_plan || asides) && self.session == new.session)
    }
}

pub struct PreviewState {
    pub open: bool,
    pub tabs: Vec<PreviewTab>,
    pub active: Option<PreviewTab>,
    pub width: f32,
    pub sites: HashMap<SessionId, Site>,
    pub boards: HashMap<SessionId, Board>,
    pub drafts: HashMap<SessionId, SideDraft>,
    pub notes: HashMap<(SessionId, String), LineNotes>,
    pub anywhere: HashSet<String>,
    pub as_written: HashSet<String>,
    pub whole_window: bool,
}

impl PreviewState {
    pub fn tabs_of(&self, session: SessionId) -> impl Iterator<Item = &PreviewTab> {
        self.tabs.iter().filter(move |t| t.session == session)
    }

    pub fn needs_file(&self, session: SessionId, path: &str, shown: Option<SessionId>) -> bool {
        let is_shown = shown == Some(session);
        let is_open =
            |tab: &PreviewTab| matches!(&tab.kind, PreviewKind::File(known) if known == path);
        let is_on = |board: &Board| board.has(path) && (is_shown || !board.is_saved());
        (is_shown && self.tabs_of(session).any(is_open))
            || self.boards.get(&session).is_some_and(is_on)
    }

    pub fn active_of(&self, session: SessionId) -> Option<&PreviewTab> {
        self.active
            .as_ref()
            .filter(|t| t.session == session && self.tabs.contains(t))
            .or_else(|| self.tabs_of(session).next())
    }

    pub fn is_shown_in(&self, session: SessionId) -> bool {
        self.open && self.active_of(session).is_some()
    }

    pub fn agent_of(&self, session: SessionId) -> Option<SessionId> {
        match self.active_of(session)?.kind {
            PreviewKind::Agent(talk) | PreviewKind::Aside(talk) if self.open => Some(talk),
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
        if tab.kind == PreviewKind::Board {
            self.boards.entry(tab.session).or_default();
        }
        match self.tabs.iter_mut().find(|known| known.gives_way_to(&tab)) {
            Some(known) => *known = tab.clone(),
            None => self.tabs.push(tab.clone()),
        }
        self.active = Some(tab);
        self.open = true;
    }

    pub fn forget(&mut self, session: SessionId) {
        let kind = PreviewKind::Aside(session);
        if let Some(tab) = self.tabs.iter().find(|tab| tab.kind == kind).cloned() {
            self.close(&tab);
        }
        self.drafts.remove(&session);
        self.tabs.retain(|tab| tab.session != session);
        self.active.take_if(|tab| tab.session == session);
        self.boards.remove(&session);
        self.sites.remove(&session);
        self.notes.retain(|(known, _), _| *known != session);
    }

    pub fn close(&mut self, tab: &PreviewTab) {
        let Some(pos) = self.tabs.iter().position(|t| t == tab) else {
            return;
        };
        self.tabs.remove(pos);
        match &tab.kind {
            PreviewKind::Site => {
                self.sites.remove(&tab.session);
            }
            PreviewKind::File(path) => {
                self.notes.remove(&(tab.session, path.clone()));
            }
            _ => {}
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
            self.whole_window = false;
        }
    }
}
