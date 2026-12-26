mod mcp;
mod own_provider;
pub(super) mod saved;

use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};

use common::{PermissionMode, ProviderKind};

use crate::state::side_panels::studio::stage::Habits;
use crate::themes::LookChoice;

pub use mcp::{McpForm, McpPage, McpRow};
pub use own_provider::OwnForm;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SettingsPage {
    #[default]
    General,
    Appearance,
    Providers,
    Usage,
    WebSearch,
    McpServers,
    Agents,
    Skills,
    Shortcuts,
    About,
}

impl SettingsPage {
    pub const ALL: [Self; 10] = [
        Self::General,
        Self::Appearance,
        Self::Providers,
        Self::Usage,
        Self::WebSearch,
        Self::McpServers,
        Self::Agents,
        Self::Skills,
        Self::Shortcuts,
        Self::About,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::General => "General",
            Self::Appearance => "Appearance",
            Self::Providers => "Providers",
            Self::Usage => "Usage",
            Self::WebSearch => "Web search",
            Self::McpServers => "MCP servers",
            Self::Agents => "Agents",
            Self::Skills => "Skills",
            Self::Shortcuts => "Shortcuts",
            Self::About => "About",
        }
    }

    pub fn shows_prompts(self) -> bool {
        matches!(self, Self::Agents | Self::Skills)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ProvidersTab {
    #[default]
    Keys,
    Plans,
}

#[derive(Default)]
pub struct SettingsState {
    pub open: bool,
    pub page: SettingsPage,
    pub tab: ProvidersTab,
    pub editing: Option<ProviderKind>,
    pub own: Option<OwnForm>,
    pub mcp: McpPage,
    pub key: String,
    pub url: String,
    pub show_key: bool,
    pub focus_key: bool,
    pub usage_read: Option<f64>,
}

impl SettingsState {
    pub fn is_inside(&self) -> bool {
        self.editing.is_some() || self.own.is_some() || self.mcp != McpPage::List
    }

    pub fn back(&mut self) {
        self.edit(None, "");
        self.mcp = McpPage::List;
    }

    pub fn edit(&mut self, kind: Option<ProviderKind>, url: &str) {
        self.editing = kind;
        self.own = None;
        self.key.clear();
        self.url = url.to_owned();
        self.show_key = false;
        self.focus_key = false;
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ThemeChoice {
    #[default]
    Dark,
    Light,
    System,
}

impl ThemeChoice {
    pub const ALL: [Self; 3] = [Self::Dark, Self::Light, Self::System];

    pub fn label(self) -> &'static str {
        match self {
            Self::Dark => "Dark",
            Self::Light => "Light",
            Self::System => "System",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct UsageView {
    pub folded: BTreeSet<ProviderKind>,
    pub hidden: BTreeSet<ProviderKind>,
}

impl UsageView {
    pub fn turn_folded(&mut self, provider: ProviderKind) {
        turn(&mut self.folded, provider);
    }

    pub fn turn_hidden(&mut self, provider: ProviderKind) {
        turn(&mut self.hidden, provider);
    }
}

fn turn(all: &mut BTreeSet<ProviderKind>, provider: ProviderKind) {
    if !all.remove(&provider) {
        all.insert(provider);
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Prefs {
    pub mode: PermissionMode,
    pub knows_full_auto: bool,
    pub knows_plans: bool,
    pub theme: ThemeChoice,
    pub show_mascot: bool,
    pub mascot_naps: bool,
    pub send_with_enter: bool,
    pub close_to_tray: bool,
    pub desktop_ferris: bool,
    pub announce_answers: bool,
    pub seen_release: String,
    pub usage: UsageView,
    pub look: LookChoice,
    pub studio: Habits,
}

impl Default for Prefs {
    fn default() -> Self {
        Self {
            mode: PermissionMode::default(),
            knows_full_auto: false,
            knows_plans: false,
            theme: ThemeChoice::default(),
            show_mascot: true,
            mascot_naps: true,
            send_with_enter: true,
            close_to_tray: true,
            desktop_ferris: true,
            announce_answers: true,
            seen_release: String::new(),
            usage: UsageView::default(),
            look: LookChoice::default(),
            studio: Habits::default(),
        }
    }
}
