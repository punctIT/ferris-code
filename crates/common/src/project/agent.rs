use serde::{Deserialize, Serialize};

use crate::{Origin, SubagentKind};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AgentInfo {
    pub kind: SubagentKind,
    pub description: String,
    pub can: Abilities,
    pub model: Option<String>,
    pub origin: Origin,
    pub file: Option<String>,
}

impl AgentInfo {
    pub fn is_called(&self, name: &str) -> bool {
        self.kind.name().to_lowercase() == name.to_lowercase()
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Abilities {
    pub look: bool,
    pub change_files: bool,
    pub run_commands: bool,
    pub use_servers: bool,
}

impl Abilities {
    pub fn only_looking(self) -> Self {
        Self {
            look: self.look,
            ..Self::default()
        }
    }

    pub fn anything(self) -> bool {
        self != Self::default()
    }
}
