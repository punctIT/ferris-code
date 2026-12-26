use serde::{Deserialize, Serialize};

use crate::Effort;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum ProviderKind {
    Groq,
    Anthropic,
    OpenAi,
    ChatGpt,
    Google,
    Mistral,
    DeepSeek,
    OpenRouter,
    AtomicChat,
    Local,
    Own(u32),
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Thinking {
    #[default]
    Never,
    Optional,
    #[serde(alias = "reducible")]
    Always,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Sight {
    #[default]
    Unknown,
    Yes,
    No,
}

impl From<bool> for Sight {
    fn from(sees: bool) -> Self {
        if sees { Self::Yes } else { Self::No }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ModelInfo {
    pub id: String,
    pub provider: ProviderKind,
    pub name: String,
    pub short: String,
    pub available: bool,
    pub uses_tools: bool,
    pub draws: bool,
    pub note: Option<String>,
    pub thinking: Thinking,
    pub efforts: Vec<Effort>,
    pub sight: Sight,
}
