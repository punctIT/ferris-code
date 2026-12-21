//! Starea interfeței (ce e deschis, ce scrie utilizatorul) și acțiunile cerute de ecrane.
//!
//! Ecranele citesc [`crate::store::Store`] și [`UiState`] și pun în listă [`Action`]-uri;
//! aplicația le execută la finalul frame-ului (trimite cereri la backend, schimbă ecranul).

use std::collections::HashSet;

use common::{MessageId, PermissionMode, ProcessId, SessionId, SessionKind, Workspace};

/// Ce arată zona din mijloc.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum View {
    /// "What are we building?" (o sesiune nouă).
    NewSession,
    Session(SessionId),
}

/// Ce a scris utilizatorul în composer și ce a ales.
pub struct ComposerState {
    pub text: String,
    pub model: String,
    pub mode: PermissionMode,
    /// Folderul pentru sesiunile noi de cod.
    pub workspace: Workspace,
}

/// Un apel de unealtă dintr-un mesaj, ca să ținem minte dacă e deschis sau închis.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ToolKey {
    pub session: SessionId,
    pub message: MessageId,
    pub block: usize,
}

/// Ce poate arăta panoul de previzualizare.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum PreviewKind {
    /// Toate modificările din sesiune.
    Changes,
    File(String),
    /// Ieșirea unei comenzi din fundal.
    Process(ProcessId),
}

/// Un tab din panoul de previzualizare (fiecare sesiune are tab-urile ei).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct PreviewTab {
    pub session: SessionId,
    pub kind: PreviewKind,
}

pub struct PreviewState {
    pub open: bool,
    pub tabs: Vec<PreviewTab>,
    pub active: Option<PreviewTab>,
    /// Lățimea panoului; se schimbă trăgând de marginea din stânga.
    pub width: f32,
}

impl PreviewState {
    pub const MIN_WIDTH: f32 = 340.0;
    pub const MAX_WIDTH: f32 = 960.0;

    pub fn tabs_of(&self, session: SessionId) -> impl Iterator<Item = &PreviewTab> {
        self.tabs.iter().filter(move |t| t.session == session)
    }

    /// Tab-ul arătat pentru o sesiune: cel ales, altfel primul.
    pub fn active_of(&self, session: SessionId) -> Option<&PreviewTab> {
        self.active
            .as_ref()
            .filter(|t| t.session == session && self.tabs.contains(t))
            .or_else(|| self.tabs_of(session).next())
    }

    /// Deschide (sau alege) un tab și arată panoul.
    pub fn show(&mut self, tab: PreviewTab) {
        if !self.tabs.contains(&tab) {
            self.tabs.push(tab.clone());
        }
        self.active = Some(tab);
        self.open = true;
    }

    /// Închide un tab; alege vecinul lui, sau închide panoul dacă era ultimul al sesiunii.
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

pub struct UiState {
    /// Ce listă arată sidebar-ul (Code sau Chat).
    pub kind: SessionKind,
    pub view: View,
    history: Vec<View>,
    history_pos: usize,
    pub sidebar_open: bool,
    pub details_open: bool,
    pub settings_open: bool,
    pub search_open: bool,
    pub search: String,
    pub composer: ComposerState,
    pub collapsed_groups: HashSet<String>,
    /// Uneltele deschise / închise de mână (altfel se folosește starea implicită).
    pub tool_toggles: HashSet<ToolKey>,
    pub reduce_motion: bool,
    pub preview: PreviewState,
    /// Ultima dată (timpul egui) când a mișcat utilizatorul ceva; Ferris adoarme după un timp.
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
            settings_open: false,
            search_open: false,
            search: String::new(),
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
    /// Schimbă ecranul și îl ține minte pentru Înapoi / Înainte.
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

    /// Mută în istoric; întoarce ecranul nou, dacă s-a mutat.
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

    /// Scoate din istoric o sesiune care nu mai există.
    pub fn forget(&mut self, id: SessionId) {
        self.history.retain(|v| *v != View::Session(id));
        if self.history.is_empty() {
            self.history.push(View::NewSession);
        }
        self.history_pos = self.history_pos.min(self.history.len() - 1);
        self.view = self.history[self.history_pos];
    }

    /// Dacă un apel de unealtă e deschis: implicit da pentru diff-uri scurte și comenzi.
    pub fn tool_expanded(&self, key: ToolKey, default_open: bool) -> bool {
        default_open != self.tool_toggles.contains(&key)
    }
}

/// Ce pot cere ecranele.
#[derive(Debug, Clone, PartialEq)]
pub enum Action {
    NewSession,
    OpenSession(SessionId),
    SetKind(SessionKind),
    History {
        forward: bool,
    },
    ToggleSidebar,
    ToggleDetails,
    /// Arată / ascunde panoul de previzualizare (îl umple cu "Changes" dacă e gol).
    TogglePreview,
    /// Deschide un tab în previzualizare (citește fișierul de la backend, dacă e nevoie).
    OpenPreview(PreviewKind),
    ClosePreview(PreviewTab),
    /// Oprește o comandă din fundal a sesiunii deschise.
    StopProcess(ProcessId),
    ToggleSearch,
    OpenSettings,
    /// Trimite textul din composer.
    Send,
    /// Oprește ce face agentul.
    Interrupt,
    SelectModel(String),
    CycleMode,
    ToggleGroup(String),
    ToggleTool(ToolKey),
    Copy(String),
    /// Trimite din nou ultimul mesaj al utilizatorului.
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
        // un ecran nou taie ce era "înainte"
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
        // închide tab-ul activ: trece la cel de după el
        ui.preview.close(&tab(PreviewKind::File("a.rs".into())));
        assert_eq!(
            ui.preview.active_of(s),
            Some(&tab(PreviewKind::File("b.rs".into())))
        );
        // altă sesiune nu vede tab-urile astea
        assert_eq!(ui.preview.active_of(SessionId(2)), None);
        ui.preview.close(&tab(PreviewKind::File("b.rs".into())));
        ui.preview.close(&tab(PreviewKind::Changes));
        assert!(!ui.preview.open);
    }
}
