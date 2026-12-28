mod choosing_models;
mod keys;

use agent::fake::TestFolder;
use agent::provider::Thought;
use common::{AllowedModels, Choice, Effort, ProviderStatus, Sight, Thinking};

use super::*;
use crate::storage::MemoryKeys;

const GROQ: ProviderKind = ProviderKind::Groq;

fn model(id: &str) -> RemoteModel {
    RemoteModel {
        id: id.into(),
        name: None,
        context_window: Some(131_072),
        longest_answer: None,
        thinking: Thinking::Never,
        efforts: Vec::new(),
        draws: false,
        sight: Sight::Unknown,
    }
}

fn with_key(key: &str) -> ProviderUpdate {
    ProviderUpdate {
        kind: GROQ,
        enabled: true,
        api_key: Some(key.into()),
        base_url: String::new(),
    }
}

fn within(allowed: AllowedModels) -> Bounds {
    Bounds {
        allowed,
        provider: GROQ,
        model: "openai/gpt-oss-120b".into(),
    }
}

fn groq(providers: &Providers) -> ProviderInfo {
    providers.infos().remove(0)
}
