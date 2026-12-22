use std::fmt;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum McpPlace {
    Program(String),
    Address(String),
}

impl McpPlace {
    pub fn text(&self) -> &str {
        match self {
            Self::Program(text) | Self::Address(text) => text,
        }
    }

    pub fn is_program(&self) -> bool {
        matches!(self, Self::Program(_))
    }
}

#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct McpDraft {
    pub instead_of: Option<String>,
    pub name: String,
    pub place: McpPlace,
    pub key: Option<String>,
    pub secrets: Vec<McpSecret>,
}

impl fmt::Debug for McpDraft {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("McpDraft")
            .field("name", &self.name)
            .field("place", &self.place)
            .field("secrets", &self.secrets)
            .finish_non_exhaustive()
    }
}

#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct McpSecret {
    pub name: String,
    pub value: Option<String>,
}

impl fmt::Debug for McpSecret {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}=…", self.name)
    }
}
