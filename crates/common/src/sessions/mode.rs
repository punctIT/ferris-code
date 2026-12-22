use serde::{Deserialize, Serialize};

use crate::AgentModels;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub enum PermissionMode {
    #[default]
    AskBeforeEdits,
    AutoAcceptEdits,
    Plan,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HowToAnswer {
    pub model: String,
    pub mode: PermissionMode,
    pub thinking: bool,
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
