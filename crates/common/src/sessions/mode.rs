use serde::{Deserialize, Serialize};

use crate::{AgentModels, Effort};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub enum PermissionMode {
    #[default]
    AskBeforeEdits,
    AutoAcceptEdits,
    Plan,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Choice {
    pub model: String,
    pub mode: PermissionMode,
    pub thinking: bool,
    pub effort: Option<Effort>,
}

impl Default for Choice {
    fn default() -> Self {
        Self {
            model: String::new(),
            mode: PermissionMode::default(),
            thinking: true,
            effort: None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HowToAnswer {
    pub choice: Choice,
    pub agents: AgentModels,
}

impl PermissionMode {
    pub const ALL: [Self; 3] = [Self::AskBeforeEdits, Self::AutoAcceptEdits, Self::Plan];

    pub fn only_plans(self) -> bool {
        self == Self::Plan
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::AskBeforeEdits => "ask before edits",
            Self::AutoAcceptEdits => "auto-accept edits",
            Self::Plan => "plan mode",
        }
    }

    pub fn next(self) -> Self {
        match self {
            Self::AskBeforeEdits => Self::AutoAcceptEdits,
            Self::AutoAcceptEdits => Self::Plan,
            Self::Plan => Self::AskBeforeEdits,
        }
    }
}
