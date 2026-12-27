use std::fmt;

use serde::{Deserialize, Serialize};

use crate::ProviderKind;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Speaks {
    #[default]
    OpenAi,
    Claude,
}

impl Speaks {
    pub const ALL: [Self; 2] = [Self::OpenAi, Self::Claude];

    pub fn label(self) -> &'static str {
        match self {
            Self::OpenAi => "OpenAI",
            Self::Claude => "Claude",
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct OwnProvider {
    pub speaks: Speaks,
    pub models: Vec<String>,
    pub window: Option<u32>,
}

#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProviderDraft {
    pub instead_of: Option<ProviderKind>,
    pub name: String,
    pub base_url: String,
    pub api_key: Option<String>,
    pub own: OwnProvider,
}

impl fmt::Debug for ProviderDraft {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ProviderDraft")
            .field("instead_of", &self.instead_of)
            .field("name", &self.name)
            .field("own", &self.own)
            .finish_non_exhaustive()
    }
}
