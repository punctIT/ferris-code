use std::collections::BTreeSet;
use std::path::Path;

use common::{AgentModels, Effort};
use serde::{Deserialize, Serialize};

use crate::state::side_panels::panels::{DETAILS, DetailsList, PREVIEW, PanelSize, SIDEBAR};
use crate::state::{Prefs, UiState};

const SMALLEST: u32 = 50;
const LARGEST: u32 = 200;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Saved {
    interface_size: u32,
    reduce_motion: bool,
    recent_folders: Vec<String>,
    model: String,
    thinking: bool,
    effort: Option<Effort>,
    shows_thinking: bool,
    hidden_lists: BTreeSet<DetailsList>,
    agent_models: AgentModels,
    panels: Widths,
    preferences: Prefs,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
struct Widths {
    sidebar: u32,
    details: u32,
    preview: u32,
}

impl Default for Widths {
    fn default() -> Self {
        Self {
            sidebar: SIDEBAR.usual as u32,
            details: DETAILS.usual as u32,
            preview: PREVIEW.usual as u32,
        }
    }
}

impl Default for Saved {
    fn default() -> Self {
        Self::of(&UiState::default(), 1.0)
    }
}

impl Saved {
    pub fn of(state: &UiState, zoom: f32) -> Self {
        Self {
            interface_size: (zoom * 100.0).round() as u32,
            reduce_motion: state.reduce_motion,
            recent_folders: state
                .composer
                .recent
                .iter()
                .filter(|folder| Path::new(folder).is_absolute())
                .cloned()
                .collect(),
            model: state.composer.usual.model.clone(),
            thinking: state.composer.usual.thinking,
            effort: state.composer.usual.effort,
            shows_thinking: state.shows_thinking,
            hidden_lists: state.hidden_lists.clone(),
            agent_models: state.composer.agents.clone(),
            panels: Widths {
                sidebar: state.sidebar.width.round() as u32,
                details: state.details.width.round() as u32,
                preview: state.preview.width.round() as u32,
            },
            preferences: state.prefs.clone(),
        }
    }

    pub fn restore(&self, state: &mut UiState) {
        state.reduce_motion = self.reduce_motion;
        state.hidden_lists.clone_from(&self.hidden_lists);
        state.prefs = self.preferences.clone();
        state.shows_thinking = self.shows_thinking;
        state.sidebar.width = width(self.panels.sidebar, &SIDEBAR);
        state.details.width = width(self.panels.details, &DETAILS);
        state.preview.width = width(self.panels.preview, &PREVIEW);
        state.composer.remember(&self.recent_folders);
        state.composer.usual.model.clone_from(&self.model);
        state.composer.usual.mode = self.preferences.mode;
        state.composer.usual.thinking = self.thinking;
        state.composer.usual.effort = self.effort;
        state.composer.agents.clone_from(&self.agent_models);
    }

    pub fn zoom(&self) -> f32 {
        self.interface_size.clamp(SMALLEST, LARGEST) as f32 / 100.0
    }
}

fn width(saved: u32, size: &PanelSize) -> f32 {
    (saved as f32).clamp(size.min, size.max)
}

#[cfg(test)]
mod tests {
    use common::{PermissionMode, ProviderKind};

    use super::*;
    use crate::state::ThemeChoice;

    #[test]
    fn what_was_saved_comes_back() {
        let folder = std::env::temp_dir().to_string_lossy().into_owned();
        let mut before = UiState::default();
        before.prefs.theme = ThemeChoice::Light;
        before.prefs.show_mascot = false;
        before.prefs.usage.turn_folded(ProviderKind::Groq);
        before.prefs.usage.turn_hidden(ProviderKind::Local);
        before.prefs.mode = PermissionMode::AutoAcceptEdits;
        before.reduce_motion = true;
        before.shows_thinking = true;
        before.sidebar.width = 333.4;
        before.hidden_lists.insert(DetailsList::Processes);
        before.composer.usual.model = "groq/fast".into();
        before.composer.usual.thinking = false;
        before.composer.usual.effort = Some(Effort::High);
        before.composer.agents.explore = Some("google/neon".into());
        before
            .composer
            .remember(&[folder.clone(), "~/sample".into()]);
        let text = toml::to_string_pretty(&Saved::of(&before, 1.25)).unwrap();

        let saved: Saved = toml::from_str(&text).unwrap();
        let mut after = UiState::default();
        saved.restore(&mut after);
        assert_eq!(after.prefs, before.prefs);
        assert!(after.reduce_motion);
        assert!(after.shows_thinking);
        assert_eq!(after.sidebar.width, 333.0);
        assert_eq!(after.hidden_lists, before.hidden_lists);
        assert_eq!(after.composer.recent, [folder]);
        assert_eq!(after.composer.usual.model, "groq/fast");
        assert_eq!(after.composer.usual.mode, before.prefs.mode);
        assert!(!after.composer.usual.thinking);
        assert_eq!(after.composer.usual.effort, Some(Effort::High));
        assert_eq!(after.composer.agents, before.composer.agents);
        assert_eq!(saved.zoom(), 1.25);
        assert_eq!(Saved::of(&after, saved.zoom()), saved);
    }

    #[test]
    fn missing_entries_keep_their_usual_value() {
        let saved: Saved = toml::from_str("[preferences]\ntheme = \"light\"\n").unwrap();
        let mut expected = Saved::default();
        expected.preferences.theme = ThemeChoice::Light;
        assert_eq!(saved, expected);
    }

    #[test]
    fn impossible_sizes_are_corrected() {
        let text = "interface_size = 9000\n[panels]\nsidebar = 0\npreview = 50000\n";
        let saved: Saved = toml::from_str(text).unwrap();
        let mut state = UiState::default();
        saved.restore(&mut state);
        assert_eq!(state.sidebar.width, SIDEBAR.min);
        assert_eq!(state.preview.width, PREVIEW.max);
        assert_eq!(saved.zoom(), 2.0);
    }
}
