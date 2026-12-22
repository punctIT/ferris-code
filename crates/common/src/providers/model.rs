use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ProviderKind {
    Groq,
    Anthropic,
    OpenAi,
    Google,
    Mistral,
    DeepSeek,
    OpenRouter,
    AtomicChat,
    Local,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Thinking {
    #[default]
    Never,
    Optional,
    Reducible,
    Always,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ModelInfo {
    pub id: String,
    pub provider: ProviderKind,
    pub name: String,
    pub short: String,
    pub available: bool,
    pub note: Option<String>,
    pub thinking: Thinking,
}
