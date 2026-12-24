use serde::{Deserialize, Serialize};

use crate::{AgentModels, Concern, Effort};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub enum PermissionMode {
    #[default]
    AskBeforeEdits,
    AutoAcceptEdits,
    Plan,
    FullAuto,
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
    pub const ALL: [Self; 4] = [
        Self::AskBeforeEdits,
        Self::AutoAcceptEdits,
        Self::Plan,
        Self::FullAuto,
    ];

    pub fn only_plans(self) -> bool {
        self == Self::Plan
    }

    pub fn never_asks(self) -> bool {
        self == Self::FullAuto
    }

    pub fn allows(self, concern: Concern) -> bool {
        match self {
            Self::AskBeforeEdits | Self::Plan => false,
            Self::AutoAcceptEdits => concern == Concern::ChangesFiles,
            Self::FullAuto => true,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::AskBeforeEdits => "ask before edits",
            Self::AutoAcceptEdits => "auto-accept edits",
            Self::Plan => "plan mode",
            Self::FullAuto => "full auto",
        }
    }

    pub fn next(self) -> Self {
        match self {
            Self::AskBeforeEdits => Self::AutoAcceptEdits,
            Self::AutoAcceptEdits => Self::Plan,
            Self::Plan | Self::FullAuto => Self::AskBeforeEdits,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn full_auto_is_never_reached_by_going_around() {
        let mut mode = PermissionMode::default();
        for _ in 0..PermissionMode::ALL.len() * 2 {
            mode = mode.next();
            assert!(!mode.never_asks());
        }
        assert_eq!(PermissionMode::FullAuto.next(), PermissionMode::default());
    }
}
