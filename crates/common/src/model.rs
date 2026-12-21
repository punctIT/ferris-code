use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ProviderKind {
    Anthropic,
    OpenAi,
    Google,
    Mistral,
    DeepSeek,
    OpenRouter,
    Local,
}

impl ProviderKind {
    pub const ALL: [Self; 7] = [
        Self::Anthropic,
        Self::OpenAi,
        Self::Google,
        Self::Mistral,
        Self::DeepSeek,
        Self::OpenRouter,
        Self::Local,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Anthropic => "anthropic",
            Self::OpenAi => "openai",
            Self::Google => "google",
            Self::Mistral => "mistral",
            Self::DeepSeek => "deepseek",
            Self::OpenRouter => "openrouter",
            Self::Local => "local",
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Anthropic => "Anthropic",
            Self::OpenAi => "OpenAI",
            Self::Google => "Google Gemini",
            Self::Mistral => "Mistral",
            Self::DeepSeek => "DeepSeek",
            Self::OpenRouter => "OpenRouter",
            Self::Local => "Ollama",
        }
    }

    pub fn needs_key(self) -> bool {
        self != Self::Local
    }

    pub fn default_url(self) -> &'static str {
        match self {
            Self::Anthropic => "https://api.anthropic.com",
            Self::OpenAi => "https://api.openai.com/v1",
            Self::Google => "https://generativelanguage.googleapis.com",
            Self::Mistral => "https://api.mistral.ai/v1",
            Self::DeepSeek => "https://api.deepseek.com",
            Self::OpenRouter => "https://openrouter.ai/api/v1",
            Self::Local => "http://localhost:11434",
        }
    }

    pub fn key_placeholder(self) -> &'static str {
        match self {
            Self::Anthropic => "sk-ant-…",
            Self::OpenAi | Self::DeepSeek => "sk-…",
            Self::Google => "AIza…",
            Self::OpenRouter => "sk-or-…",
            Self::Mistral | Self::Local => "",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ModelInfo {
    pub id: String,
    pub provider: ProviderKind,
    pub name: String,
    pub short: String,
    pub available: bool,
    pub note: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub enum PermissionMode {
    #[default]
    AskBeforeEdits,
    AutoAcceptEdits,
    Plan,
}

impl PermissionMode {
    pub const ALL: [Self; 3] = [Self::AskBeforeEdits, Self::AutoAcceptEdits, Self::Plan];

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
