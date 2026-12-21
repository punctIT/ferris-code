use std::collections::HashSet;

use common::{
    MessageId, PermissionMode, ProcessId, ProviderKind, ProviderUpdate, SessionId, SessionKind,
    Workspace,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum View {
    NewSession,
    Session(SessionId),
}

pub struct ComposerState {
    pub text: String,
    pub model: String,
    pub mode: PermissionMode,
    pub workspace: Workspace,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ToolKey {
    pub session: SessionId,
    pub message: MessageId,
    pub block: usize,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum PreviewKind {
    Changes,
    File(String),
    Process(ProcessId),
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
    pub const MIN_WIDTH: f32 = 340.0;
    pub const MAX_WIDTH: f32 = 960.0;

    pub fn tabs_of(&self, session: SessionId) -> impl Iterator<Item = &PreviewTab> {
        self.tabs.iter().filter(move |t| t.session == session)
    }

    pub fn active_of(&self, session: SessionId) -> Option<&PreviewTab> {
        self.active
            .as_ref()
            .filter(|t| t.session == session && self.tabs.contains(t))
            .or_else(|| self.tabs_of(session).next())
    }

    pub fn show(&mut self, tab: PreviewTab) {
        if !self.tabs.contains(&tab) {
            self.tabs.push(tab.clone());
        }
        self.active = Some(tab);
        self.open = true;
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

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SettingsPage {
    #[default]
    General,
    Appearance,
    Providers,
    Shortcuts,
    About,
}

impl SettingsPage {
    pub const ALL: [Self; 5] = [
        Self::General,
        Self::Appearance,
        Self::Providers,
        Self::Shortcuts,
        Self::About,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::General => "General",
            Self::Appearance => "Appearance",
            Self::Providers => "Providers",
            Self::Shortcuts => "Shortcuts",
            Self::About => "About",
        }
    }
}

#[derive(Default)]
pub struct SettingsState {
    pub open: bool,
    pub page: SettingsPage,
    pub editing: Option<ProviderKind>,
    pub key: String,
    pub url: String,
    pub show_key: bool,
}

impl SettingsState {
    pub fn edit(&mut self, kind: Option<ProviderKind>, url: &str) {
        self.editing = kind;
        self.key.clear();
        self.url = url.to_owned();
        self.show_key = false;
    }
}

#[derive(Default)]
pub struct SearchState {
    pub open: bool,
    pub query: String,
    pub selected: usize,
    pub focus: bool,
}

pub struct Prefs {
    pub show_mascot: bool,
    pub mascot_naps: bool,
    pub send_with_enter: bool,
    pub close_to_tray: bool,
    pub desktop_ferris: bool,
}

impl Default for Prefs {
    fn default() -> Self {
        Self {
            show_mascot: true,
            mascot_naps: true,
            send_with_enter: true,
            close_to_tray: true,
            desktop_ferris: true,
        }
    }
}

pub struct UiState {
    pub kind: SessionKind,
    pub view: View,
    history: Vec<View>,
    history_pos: usize,
    pub sidebar_open: bool,
    pub details_open: bool,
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
            sidebar_open: true,
            details_open: true,
            settings: SettingsState::default(),
            search: SearchState::default(),
            prefs: Prefs::default(),
            composer: ComposerState {
                text: String::new(),
                model: "claude-opus-5-5".into(),
                mode: PermissionMode::default(),
                workspace: Workspace {
                    folder: "~/projects/rust-code".into(),
                    branch: Some("main".into()),
                },
            },
            collapsed_groups: HashSet::new(),
            tool_toggles: HashSet::new(),
            reduce_motion: false,
            tray: false,
            preview: PreviewState {
                open: false,
                tabs: Vec::new(),
                active: None,
                width: 520.0,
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

#[derive(Debug, Clone, PartialEq)]
pub enum Action {
    NewSession,
    OpenSession(SessionId),
    SetKind(SessionKind),
    History { forward: bool },
    ToggleSidebar,
    ToggleDetails,
    TogglePreview,
    OpenPreview(PreviewKind),
    ClosePreview(PreviewTab),
    StopProcess(ProcessId),
    ToggleSearch,
    OpenSettings(Option<SettingsPage>),
    SetZoom(f32),
    Quit,
    SetMode(PermissionMode),
    UpdateProvider(ProviderUpdate),
    ForgetProviderKey(ProviderKind),
    TestProvider(ProviderKind),
    Send,
    Interrupt,
    SelectModel(String),
    CycleMode,
    ToggleGroup(String),
    ToggleTool(ToolKey),
    Copy(String),
    Retry,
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
