use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::SessionId;

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SubagentKind {
    Explore,
    General,
    Own(String),
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct AgentModels {
    pub explore: Option<String>,
    pub general: Option<String>,
    pub own: BTreeMap<String, String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum AllowedModels {
    #[default]
    SameModel,
    SameProvider,
    AnyModel,
}

impl AllowedModels {
    pub const ALL: [Self; 3] = [Self::SameModel, Self::SameProvider, Self::AnyModel];
}

impl AgentModels {
    pub fn of(&self, kind: &SubagentKind) -> Option<&str> {
        match kind {
            SubagentKind::Explore => self.explore.as_deref(),
            SubagentKind::General => self.general.as_deref(),
            SubagentKind::Own(name) => self.own.get(name).map(String::as_str),
        }
    }

    pub fn set(&mut self, kind: SubagentKind, model: Option<String>) {
        match (kind, model) {
            (SubagentKind::Explore, model) => self.explore = model,
            (SubagentKind::General, model) => self.general = model,
            (SubagentKind::Own(name), Some(model)) => {
                self.own.insert(name, model);
            }
            (SubagentKind::Own(name), None) => {
                self.own.remove(&name);
            }
        }
    }
}

impl SubagentKind {
    pub const BUILT_IN: [Self; 2] = [Self::Explore, Self::General];

    pub fn name(&self) -> &str {
        match self {
            Self::Explore => "explore",
            Self::General => "general",
            Self::Own(name) => name,
        }
    }

    pub fn label(&self) -> &str {
        match self {
            Self::Explore => "Explore",
            Self::General => "General",
            Self::Own(name) => name,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum SubagentState {
    Queued,
    Working,
    NeedsInput,
    Done,
    Failed,
    Stopped,
}

impl SubagentState {
    pub fn is_over(self) -> bool {
        matches!(self, Self::Done | Self::Failed | Self::Stopped)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Subagent {
    pub session: SessionId,
    pub kind: SubagentKind,
    pub title: String,
    #[serde(default)]
    pub model: Option<String>,
    pub state: SubagentState,
    pub doing: Option<String>,
    pub steps: u32,
    pub seconds: u32,
}
