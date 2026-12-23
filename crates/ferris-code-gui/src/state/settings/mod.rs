mod mcp;

use serde::{Deserialize, Serialize};

use common::ProviderKind;

pub use mcp::{McpForm, McpPage, McpRow};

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

#[derive(Default)]
pub struct SettingsState {
    pub open: bool,
    pub page: SettingsPage,
    pub editing: Option<ProviderKind>,
    pub mcp: McpPage,
    pub key: String,
    pub url: String,
    pub show_key: bool,
    pub focus_key: bool,
    pub usage_due: f64,
}

impl SettingsState {
    pub fn is_inside(&self) -> bool {
        self.editing.is_some() || self.mcp != McpPage::List
    }

    pub fn back(&mut self) {
        self.edit(None, "");
        self.mcp = McpPage::List;
    }

    pub fn edit(&mut self, kind: Option<ProviderKind>, url: &str) {
        self.editing = kind;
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

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Prefs {
    pub theme: ThemeChoice,
    pub show_mascot: bool,
    pub mascot_naps: bool,
    pub send_with_enter: bool,
    pub close_to_tray: bool,
    pub desktop_ferris: bool,
    pub announce_answers: bool,
}

impl Default for Prefs {
    fn default() -> Self {
        Self {
            theme: ThemeChoice::default(),
            show_mascot: true,
            mascot_naps: true,
            send_with_enter: true,
            close_to_tray: true,
            desktop_ferris: true,
            announce_answers: true,
        }
    }
}
