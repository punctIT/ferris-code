mod action;
mod appearance;
pub(super) mod composer;
mod earlier;
mod navigation;
pub mod popups;
mod settings;
pub mod side_panels;
#[cfg(test)]
mod tests;

use std::collections::{BTreeSet, HashMap, HashSet};

use common::client::words::Greeting;
use common::{Choice, HowToAnswer, SessionId, SessionKind};

use crate::state::appearance::Appearance;
use crate::state::composer::drafts::Drafts;
use crate::state::composer::suggestions::Scope;
use crate::state::side_panels::panels;
use crate::state::store::Store;

pub use common::client::store::{self, PlanId};

pub use action::{Action, ToolKey};
pub use appearance::LookPart;
pub use composer::reply::ReplyState;
pub use composer::{ComposerState, FolderAnswer, Pick, Written};
pub use earlier::{EarlierWish, EarlierWishes};
pub use navigation::View;
pub use popups::dialog::Dialog;
pub use popups::notices::SharedNotices;
pub use settings::saved::Saved;
pub use settings::{
    McpForm, McpPage, McpRow, OwnForm, Prefs, ProvidersTab, SettingsPage, SettingsState,
    ThemeChoice,
};
pub use side_panels::panels::{DetailsList, SidePanel};
pub use side_panels::preview::git::GitDesk;
pub use side_panels::preview::line_notes::LineNotes;
pub use side_panels::preview::{PreviewKind, PreviewState, PreviewTab};
pub use side_panels::talks::team_view::{TeamLook, TeamView};

#[derive(Default)]
pub struct SearchState {
    pub open: bool,
    pub query: String,
    pub selected: usize,
    pub focus: bool,
}

pub struct UiState {
    pub kind: SessionKind,
    pub view: View,
    pub greeting: Greeting,
    history: Vec<View>,
    history_pos: usize,
    pub sidebar: SidePanel,
    pub details: SidePanel,
    pub settings: SettingsState,
    pub search: SearchState,
    pub prefs: Prefs,
    pub appearance: Appearance,
    pub composer: ComposerState,
    drafts: Drafts,
    pub dialog: Option<Dialog>,
    pub reply: ReplyState,
    pub collapsed_groups: HashSet<String>,
    pub unfolded: HashMap<String, usize>,
    pub hidden_lists: BTreeSet<DetailsList>,
    pub tool_toggles: HashSet<ToolKey>,
    pub shown_thinking: HashSet<SessionId>,
    pub earlier: EarlierWishes,
    pub reduce_motion: bool,
    pub tray: bool,
    pub preview: PreviewState,
    pub git: HashMap<String, GitDesk>,
    pub last_input: f64,
    pub notices: SharedNotices,
}

impl Default for UiState {
    fn default() -> Self {
        Self {
            kind: SessionKind::Code,
            view: View::NewSession,
            greeting: Greeting::default(),
            history: vec![View::NewSession],
            history_pos: 0,
            sidebar: SidePanel::opened(&panels::SIDEBAR),
            details: SidePanel::opened(&panels::DETAILS),
            settings: SettingsState::default(),
            search: SearchState::default(),
            prefs: Prefs::default(),
            appearance: Appearance::default(),
            composer: ComposerState::default(),
            drafts: Drafts::default(),
            dialog: None,
            reply: ReplyState::default(),
            collapsed_groups: HashSet::new(),
            unfolded: HashMap::new(),
            hidden_lists: BTreeSet::new(),
            tool_toggles: HashSet::new(),
            shown_thinking: HashSet::new(),
            earlier: EarlierWishes::default(),
            reduce_motion: false,
            tray: false,
            preview: PreviewState {
                open: false,
                tabs: Vec::new(),
                active: None,
                width: panels::PREVIEW.usual,
                sites: HashMap::new(),
                boards: HashMap::new(),
                drafts: HashMap::new(),
                notes: HashMap::new(),
                anywhere: HashSet::new(),
                as_written: HashSet::new(),
                whole_window: false,
            },
            git: HashMap::new(),
            last_input: 0.0,
            notices: SharedNotices::default(),
        }
    }
}

impl UiState {
    pub fn folder<'a>(&'a self, store: &'a Store) -> Option<&'a str> {
        let workspace = match self.view {
            View::Session(id) => store.session(id)?.workspace.as_ref(),
            View::NewSession | View::Workspaces => self.composer.workspace.as_ref(),
        };
        let workspace = workspace.filter(|_| self.kind == SessionKind::Code)?;
        Some(&workspace.folder)
    }

    pub fn choice(&self, store: &Store) -> Choice {
        let session = match self.view {
            View::Session(id) => store.session(id),
            View::NewSession | View::Workspaces => None,
        };
        let own = session.and_then(|session| session.choice.as_ref());
        let mut choice = own.unwrap_or(&self.composer.usual).clone();
        if own.is_none() || store.model(&choice.model).is_none() {
            choice.model = self.usual_model(store).to_owned();
        }
        choice
    }

    pub fn providers_tab(&self, store: &Store) -> ProvidersTab {
        let model = store.model(&self.choice(store).model);
        let provider = model.and_then(|model| store.provider(model.provider));
        match provider.and_then(|provider| provider.plan.as_ref()) {
            Some(_) => ProvidersTab::Plans,
            None => ProvidersTab::Keys,
        }
    }

    pub fn usual_model<'a>(&'a self, store: &'a Store) -> &'a str {
        let favourite = store.model(&self.composer.usual.model);
        let favourite = favourite.filter(|model| model.available);
        favourite.map_or(&store.default_model, |model| &model.id)
    }

    pub fn how_to_answer(&self, store: &Store) -> HowToAnswer {
        HowToAnswer {
            choice: self.choice(store),
            agents: self.composer.agents.clone(),
        }
    }

    pub fn scope(&self, store: &Store) -> Scope {
        Scope {
            kind: self.kind,
            in_session: matches!(self.view, View::Session(_)),
            in_folder: self.folder(store).is_some(),
            mode: self.choice(store).mode,
        }
    }

    pub fn show_preview(&mut self, tab: PreviewTab) {
        if !self.preview.is_shown_in(tab.session) {
            self.details.open = false;
        }
        self.preview.show(tab);
    }

    pub fn give_back(&mut self, written: Written) {
        if self.view != View::NewSession {
            self.drafts.keep(View::NewSession, written);
        } else if self.composer.is_empty() {
            self.composer.take_back(written);
        }
    }

    pub fn tool_expanded(&self, key: ToolKey, default_open: bool) -> bool {
        default_open != self.tool_toggles.contains(&key)
    }
}
