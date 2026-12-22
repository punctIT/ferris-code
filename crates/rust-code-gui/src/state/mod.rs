mod action;
mod composer;
pub mod panels;
mod preview;
mod saved;
mod settings;
pub mod store;

use std::collections::HashSet;

use common::{SessionId, SessionKind};

pub use action::{Action, ToolKey};
pub use composer::{ComposerState, Pick};
pub use panels::SidePanel;
pub use preview::{PreviewKind, PreviewState, PreviewTab};
pub use saved::Saved;
pub use settings::{Prefs, SettingsPage, SettingsState, ThemeChoice};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum View {
    NewSession,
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
    history: Vec<View>,
    history_pos: usize,
    pub sidebar: SidePanel,
    pub details: SidePanel,
    pub settings: SettingsState,
    pub search: SearchState,
    pub prefs: Prefs,
    pub composer: ComposerState,
    pub collapsed_groups: HashSet<String>,
    pub tool_toggles: HashSet<ToolKey>,
    pub reduce_motion: bool,
    pub tray: bool,
    pub preview: PreviewState,
    pub last_input: f64,
}

impl Default for UiState {
    fn default() -> Self {
        Self {
            kind: SessionKind::Code,
            view: View::NewSession,
            history: vec![View::NewSession],
            history_pos: 0,
            sidebar: SidePanel::opened(&panels::SIDEBAR),
            details: SidePanel::opened(&panels::DETAILS),
            settings: SettingsState::default(),
            search: SearchState::default(),
            prefs: Prefs::default(),
            composer: ComposerState::default(),
            collapsed_groups: HashSet::new(),
            tool_toggles: HashSet::new(),
            reduce_motion: false,
            tray: false,
            preview: PreviewState {
                open: false,
                tabs: Vec::new(),
                active: None,
                width: panels::PREVIEW.usual,
            },
            last_input: 0.0,
        }
    }
}

impl UiState {
    pub fn navigate(&mut self, view: View) {
        if self.view == view {
            return;
        }
        self.history.truncate(self.history_pos + 1);
        self.history.push(view);
        self.history_pos = self.history.len() - 1;
        self.view = view;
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
        self.view = self.history[pos];
        Some(self.view)
    }

    pub fn forget(&mut self, id: SessionId) {
        self.history.retain(|v| *v != View::Session(id));
        if self.history.is_empty() {
            self.history.push(View::NewSession);
        }
        self.history_pos = self.history_pos.min(self.history.len() - 1);
        self.view = self.history[self.history_pos];
    }

    pub fn tool_expanded(&self, key: ToolKey, default_open: bool) -> bool {
        default_open != self.tool_toggles.contains(&key)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn history_goes_back_and_forward() {
        let mut ui = UiState::default();
        ui.navigate(View::Session(SessionId(1)));
        ui.navigate(View::Session(SessionId(2)));
        assert_eq!(ui.step_history(false), Some(View::Session(SessionId(1))));
        assert_eq!(ui.step_history(false), Some(View::NewSession));
        assert_eq!(ui.step_history(false), None);
        assert_eq!(ui.step_history(true), Some(View::Session(SessionId(1))));
        ui.navigate(View::Session(SessionId(3)));
        assert!(!ui.can_go_forward());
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
}
