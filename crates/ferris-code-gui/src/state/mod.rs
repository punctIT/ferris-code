mod action;
pub(super) mod composer;
pub mod notices;
mod questions;
mod saved;
mod settings;
pub mod side_panels;
pub mod store;

use std::collections::{BTreeSet, HashMap, HashSet};

use common::{Choice, HowToAnswer, SessionId, SessionKind};

use crate::state::composer::drafts::Drafts;
use crate::state::composer::greeting::Greeting;
use crate::state::composer::suggestions::Scope;
use crate::state::side_panels::panels;
use crate::state::store::Store;

pub use action::{Action, ToolKey};
pub use composer::{ComposerState, FolderAnswer, Pick, Written};
pub use notices::SharedNotices;
pub use questions::dialog::Dialog;
pub use questions::reply::ReplyState;
pub use saved::Saved;
pub use settings::{
    McpForm, McpPage, McpRow, OwnForm, Prefs, SettingsPage, SettingsState, ThemeChoice,
};
pub use side_panels::git::GitDesk;
pub use side_panels::panels::{DetailsList, SidePanel};
pub use side_panels::preview::{PlanId, PreviewKind, PreviewState, PreviewTab};
pub use side_panels::team_view::{TeamLook, TeamView};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum View {
    NewSession,
    Workspaces,
    Session(SessionId),
}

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
    pub composer: ComposerState,
    drafts: Drafts,
    pub dialog: Option<Dialog>,
    pub reply: ReplyState,
    pub collapsed_groups: HashSet<String>,
    pub unfolded: HashMap<String, usize>,
    pub hidden_lists: BTreeSet<DetailsList>,
    pub tool_toggles: HashSet<ToolKey>,
    pub shown_thinking: HashSet<SessionId>,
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
            composer: ComposerState::default(),
            drafts: Drafts::default(),
            dialog: None,
            reply: ReplyState::default(),
            collapsed_groups: HashSet::new(),
            unfolded: HashMap::new(),
            hidden_lists: BTreeSet::new(),
            tool_toggles: HashSet::new(),
            shown_thinking: HashSet::new(),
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

    pub fn navigate(&mut self, view: View) {
        if self.view == view {
            return;
        }
        if view == View::NewSession {
            self.greeting.change();
        }
        self.history.truncate(self.history_pos + 1);
        self.history.push(view);
        self.history_pos = self.history.len() - 1;
        self.turn_to(view);
    }

    fn turn_to(&mut self, view: View) {
        if self.view != view {
            self.drafts.turn(&mut self.composer, self.view, view);
            self.view = view;
            self.preview.whole_window = false;
        }
    }

    pub fn give_back(&mut self, written: Written) {
        if self.view != View::NewSession {
            self.drafts.keep(View::NewSession, written);
        } else if self.composer.is_empty() {
            self.composer.take_back(written);
        }
    }

    pub fn can_go_back(&self) -> bool {
        self.history_pos > 0
    }

    pub fn can_go_forward(&self) -> bool {
        self.history_pos + 1 < self.history.len()
    }

    pub fn step_history(&mut self, forward: bool) -> Option<View> {
        let pos = if forward {
            (self.history_pos + 1 < self.history.len()).then(|| self.history_pos + 1)?
        } else {
            self.history_pos.checked_sub(1)?
        };
        self.history_pos = pos;
        self.turn_to(self.history[pos]);
        Some(self.view)
    }

    pub fn forget(&mut self, id: SessionId) {
        let mut kept: Vec<View> = Vec::new();
        let mut place = 0;
        for (i, view) in self.history.iter().enumerate() {
            if *view != View::Session(id) && kept.last() != Some(view) {
                kept.push(*view);
            }
            if i == self.history_pos {
                place = kept.len().saturating_sub(1);
            }
        }
        if kept.is_empty() {
            kept.push(View::NewSession);
        }
        self.history = kept;
        self.history_pos = place;
        self.turn_to(self.history[place]);
        self.drafts.forget(id);
        self.preview.forget(id);
        self.dialog.take_if(|dialog| dialog.is_about(id));
    }

    pub fn tool_expanded(&self, key: ToolKey, default_open: bool) -> bool {
        default_open != self.tool_toggles.contains(&key)
    }
}

#[cfg(test)]
mod tests {
    use common::{
        Activity, MessageId, ModelInfo, PermissionMode, ProviderKind, SessionSummary, Sight,
        Thinking,
    };

    use super::*;

    #[test]
    fn every_session_keeps_its_own_choice() {
        let model = |id: &str, available| ModelInfo {
            id: id.into(),
            provider: ProviderKind::Groq,
            name: id.into(),
            short: id.into(),
            available,
            uses_tools: true,
            draws: false,
            note: None,
            thinking: Thinking::Never,
            efforts: Vec::new(),
            sight: Sight::Unknown,
        };
        let session = |id, choice| SessionSummary {
            id: SessionId(id),
            kind: SessionKind::Code,
            title: String::new(),
            pinned: false,
            activity: Activity::Idle,
            workspace: None,
            parent: None,
            aside: false,
            choice,
        };
        let choice = |model: &str, mode| Choice {
            model: model.into(),
            mode,
            thinking: false,
            effort: None,
        };
        let mut store = Store::default();
        store.models = vec![
            model("quick", true),
            model("away", false),
            model("usual", true),
        ];
        store.default_model = "quick".into();
        store.sessions = vec![
            session(1, Some(choice("away", PermissionMode::Plan))),
            session(2, None),
            session(3, Some(choice("gone", PermissionMode::Plan))),
        ];
        let mut ui = UiState::default();
        ui.composer.usual.model = "usual".into();
        let mut seen = |store: &Store, view| {
            ui.navigate(view);
            let choice = ui.choice(store);
            (choice.model, choice.mode)
        };
        let at = |id| View::Session(SessionId(id));
        let ask = PermissionMode::AskBeforeEdits;
        assert_eq!(seen(&store, View::NewSession), ("usual".into(), ask));
        assert_eq!(seen(&store, at(1)), ("away".into(), PermissionMode::Plan));
        assert_eq!(seen(&store, at(2)), ("usual".into(), ask));
        assert_eq!(seen(&store, at(3)), ("usual".into(), PermissionMode::Plan));

        store.choose(SessionId(2), &choice("quick", PermissionMode::Plan));
        assert_eq!(seen(&store, at(2)), ("quick".into(), PermissionMode::Plan));
        assert_eq!(seen(&store, at(1)).0, "away");
        assert_eq!(seen(&store, View::NewSession), ("usual".into(), ask));
        ui.composer.usual.model = "away".into();
        assert_eq!(ui.choice(&store).model, "quick");
    }

    #[test]
    fn history_goes_back_and_forward() {
        let mut ui = UiState::default();
        ui.navigate(View::Session(SessionId(1)));
        ui.navigate(View::Session(SessionId(2)));
        assert_eq!(ui.step_history(false), Some(View::Session(SessionId(1))));
        let greeting = ui.greeting.text();
        assert_eq!(ui.step_history(false), Some(View::NewSession));
        assert_eq!(ui.greeting.text(), greeting);
        assert_eq!(ui.step_history(false), None);
        assert_eq!(ui.step_history(true), Some(View::Session(SessionId(1))));
        ui.navigate(View::Session(SessionId(3)));
        assert!(!ui.can_go_forward());
    }

    #[test]
    fn opening_the_page_you_are_on_changes_nothing() {
        let mut ui = UiState::default();
        let greeting = ui.greeting.text();
        ui.navigate(View::NewSession);
        assert_eq!((ui.greeting.text(), ui.history.len()), (greeting, 1));
        ui.navigate(View::Session(SessionId(1)));
        ui.navigate(View::Session(SessionId(1)));
        assert_eq!(ui.history.len(), 2);
        ui.navigate(View::NewSession);
        assert_ne!(ui.greeting.text(), greeting);
    }

    #[test]
    fn a_deleted_session_leaves_the_history() {
        let session = |id| View::Session(SessionId(id));
        let mut ui = UiState::default();
        for id in [1, 2, 1, 3] {
            ui.navigate(session(id));
        }
        ui.forget(SessionId(1));
        assert_eq!((ui.view, ui.history.len()), (session(3), 3));
        ui.forget(SessionId(3));
        assert_eq!(ui.view, session(2));
        ui.forget(SessionId(2));
        assert_eq!((ui.view, ui.history.len()), (View::NewSession, 1));
        assert!(!ui.can_go_back() && !ui.can_go_forward());
    }

    #[test]
    fn the_agent_to_show_is_the_one_in_the_open_tab() {
        let mut preview = UiState::default().preview;
        let lead = SessionId(1);
        let tab = |kind| PreviewTab {
            session: lead,
            kind,
        };
        assert_eq!(preview.agent_of(lead), None);
        for agent in [2, 3] {
            preview.show(tab(PreviewKind::Agent(SessionId(agent))));
        }
        assert_eq!(preview.agent_of(lead), Some(SessionId(3)));
        assert_eq!(preview.agent_of(SessionId(9)), None);
        preview.close(&tab(PreviewKind::Agent(SessionId(3))));
        assert_eq!(preview.agent_of(lead), Some(SessionId(2)));
        preview.show(tab(PreviewKind::Changes));
        assert_eq!(preview.agent_of(lead), None);
        preview.show(tab(PreviewKind::Agent(SessionId(2))));
        preview.open = false;
        assert_eq!(preview.agent_of(lead), None);
    }

    #[test]
    fn a_new_plan_takes_the_place_of_the_last_one() {
        let mut preview = UiState::default().preview;
        let tab = |session, kind| PreviewTab {
            session: SessionId(session),
            kind,
        };
        let plan = |session, block| {
            let message = MessageId(4);
            tab(session, PreviewKind::Plan(PlanId { message, block }))
        };
        preview.show(plan(2, 0));
        preview.show(plan(1, 0));
        preview.show(tab(1, PreviewKind::Changes));
        preview.show(plan(1, 3));
        let tabs: Vec<_> = preview.tabs_of(SessionId(1)).cloned().collect();
        assert_eq!(tabs, [plan(1, 3), tab(1, PreviewKind::Changes)]);
        assert_eq!(preview.active_of(SessionId(1)), Some(&plan(1, 3)));
        assert_eq!(preview.tabs_of(SessionId(2)).count(), 1);
    }

    #[test]
    fn a_site_lives_as_long_as_its_tab() {
        let mut preview = UiState::default().preview;
        let tab = |session| PreviewTab {
            session: SessionId(session),
            kind: PreviewKind::Site,
        };
        preview.show(tab(1));
        preview.show(tab(2));
        let site = preview.sites.get_mut(&SessionId(1)).unwrap();
        assert!(std::mem::take(&mut site.choose_typed));
        site.go_to("https://example.com/".into());
        preview.show(tab(1));
        assert_eq!(preview.tabs_of(SessionId(1)).count(), 1);
        let site = &preview.sites[&SessionId(1)];
        assert!(site.address == "https://example.com/" && !site.choose_typed);
        preview.close(&tab(1));
        assert!(!preview.sites.contains_key(&SessionId(1)));
        preview.forget(SessionId(2));
        assert!(preview.sites.is_empty());
    }

    #[test]
    fn the_details_make_room_when_the_preview_opens() {
        let mut ui = UiState::default();
        let tab = |kind| PreviewTab {
            session: SessionId(1),
            kind,
        };
        assert!(ui.details.open);
        ui.show_preview(tab(PreviewKind::Site));
        assert!(!ui.details.open && ui.preview.open);
        ui.details.open = true;
        ui.show_preview(tab(PreviewKind::Changes));
        assert!(ui.details.open);
        ui.preview.open = false;
        ui.show_preview(tab(PreviewKind::Site));
        assert!(!ui.details.open);
    }

    #[test]
    fn preview_tabs_open_and_close() {
        let mut ui = UiState::default();
        let s = SessionId(1);
        let tab = |kind| PreviewTab { session: s, kind };
        ui.preview.show(tab(PreviewKind::Changes));
        ui.preview.show(tab(PreviewKind::File("a.rs".into())));
        ui.preview.show(tab(PreviewKind::File("b.rs".into())));
        ui.preview.show(tab(PreviewKind::File("a.rs".into())));
        assert_eq!(ui.preview.tabs.len(), 3);
        assert_eq!(
            ui.preview.active_of(s),
            Some(&tab(PreviewKind::File("a.rs".into())))
        );
        ui.preview.close(&tab(PreviewKind::File("a.rs".into())));
        assert_eq!(
            ui.preview.active_of(s),
            Some(&tab(PreviewKind::File("b.rs".into())))
        );
        assert_eq!(ui.preview.active_of(SessionId(2)), None);
        ui.preview.close(&tab(PreviewKind::File("b.rs".into())));
        ui.preview.close(&tab(PreviewKind::Changes));
        assert!(!ui.preview.open);
    }

    #[test]
    fn a_side_chat_takes_the_place_of_the_last_one_and_goes_with_its_session() {
        let mut preview = UiState::default().preview;
        let session = SessionId(1);
        let aside = |id| PreviewTab {
            session,
            kind: PreviewKind::Aside(SessionId(id)),
        };
        for id in [2, 3] {
            preview.show(aside(id));
        }
        assert_eq!(preview.tabs, [aside(3)]);
        assert_eq!(preview.agent_of(session), Some(SessionId(3)));
        preview.forget(SessionId(3));
        assert!(preview.tabs.is_empty() && !preview.open);
    }
}
