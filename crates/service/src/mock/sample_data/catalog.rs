use common::{ModelInfo, ProviderInfo, ProviderKind, ProviderStatus};

pub const DEFAULT_MODEL: &str = "claude-opus-5-5";

pub(super) fn models() -> Vec<ModelInfo> {
    let m =
        |id: &str, provider, name: &str, short: &str, available, note: Option<&str>| ModelInfo {
            id: id.into(),
            provider,
            name: name.into(),
            short: short.into(),
            available,
            note: note.map(Into::into),
        };
    vec![
        m(
            DEFAULT_MODEL,
            ProviderKind::Anthropic,
            "Claude Opus 5.5",
            "opus-5.5",
            true,
            None,
        ),
        m(
            "claude-sonnet-5-5",
            ProviderKind::Anthropic,
            "Claude Sonnet 5.5",
            "sonnet-5.5",
            true,
            None,
        ),
        m(
            "claude-haiku-5-5",
            ProviderKind::Anthropic,
            "Claude Haiku 5.5",
            "haiku-5.5",
            true,
            None,
        ),
        m(
            "gemini-pro",
            ProviderKind::Google,
            "Gemini Pro",
            "gemini-pro",
            true,
            None,
        ),
        m(
            "gemini-flash",
            ProviderKind::Google,
            "Gemini Flash",
            "gemini-flash",
            true,
            None,
        ),
        m("gpt-5", ProviderKind::OpenAi, "GPT-5", "gpt-5", false, None),
        m(
            "gpt-5-mini",
            ProviderKind::OpenAi,
            "GPT-5 mini",
            "gpt-5-mini",
            false,
            None,
        ),
        m(
            "mistral-large",
            ProviderKind::Mistral,
            "Mistral Large",
            "mistral-large",
            false,
            None,
        ),
        m(
            "deepseek-chat",
            ProviderKind::DeepSeek,
            "DeepSeek Chat",
            "deepseek",
            false,
            None,
        ),
        m(
            "openrouter-auto",
            ProviderKind::OpenRouter,
            "Auto (OpenRouter)",
            "or-auto",
            false,
            None,
        ),
        m(
            "ollama",
            ProviderKind::Local,
            "Ollama",
            "ollama",
            false,
            Some("Not running"),
        ),
    ]
}

pub(super) fn providers() -> Vec<ProviderInfo> {
    use ProviderKind as Kind;
    let p = |kind, name: &str, label: &str, key_placeholder: &str, url: &str| ProviderInfo {
        kind,
        name: name.into(),
        label: label.into(),
        needs_key: true,
        key_placeholder: key_placeholder.into(),
        default_url: url.into(),
        enabled: true,
        key_hint: None,
        base_url: url.into(),
        status: ProviderStatus::NotConfigured,
    };
    let anthropic = "https://api.anthropic.com";
    let google = "https://generativelanguage.googleapis.com";
    let ollama = "http://localhost:11434";
    vec![
        ProviderInfo {
            key_hint: Some("sk-ant…7f3a".into()),
            status: ProviderStatus::Connected { models: 3 },
            ..p(
                Kind::Anthropic,
                "Anthropic",
                "anthropic",
                "sk-ant-…",
                anthropic,
            )
        },
        p(
            Kind::OpenAi,
            "OpenAI",
            "openai",
            "sk-…",
            "https://api.openai.com/v1",
        ),
        ProviderInfo {
            key_hint: Some("AIzaSy…Q9kc".into()),
            status: ProviderStatus::Connected { models: 2 },
            ..p(Kind::Google, "Google Gemini", "google", "AIza…", google)
        },
        p(
            Kind::Mistral,
            "Mistral",
            "mistral",
            "",
            "https://api.mistral.ai/v1",
        ),
        p(
            Kind::DeepSeek,
            "DeepSeek",
            "deepseek",
            "sk-…",
            "https://api.deepseek.com",
        ),
        p(
            Kind::OpenRouter,
            "OpenRouter",
            "openrouter",
            "sk-or-…",
            "https://openrouter.ai/api/v1",
        ),
        ProviderInfo {
            needs_key: false,
            status: ProviderStatus::Failed(format!("Can't reach {ollama}")),
            ..p(Kind::Local, "Ollama", "local", "", ollama)
        },
    ]
}
