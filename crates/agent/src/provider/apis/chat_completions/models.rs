use common::{Effort, Sight, Thinking};
use serde::Deserialize;

use crate::provider::{Failure, RemoteModel};

const NOT_FOR_CHAT: [&str; 9] = [
    "whisper",
    "tts",
    "orpheus",
    "guard",
    "embed",
    "rerank",
    "moderation",
    "transcribe",
    "image",
];

#[derive(Deserialize)]
struct List {
    data: Vec<Entry>,
}

#[derive(Deserialize)]
struct Entry {
    id: String,
    #[serde(default = "yes")]
    active: bool,
    context_window: Option<u32>,
    #[serde(default)]
    owned_by: String,
}

fn yes() -> bool {
    true
}

pub(in crate::provider::apis) struct Known {
    pub thinking: fn(&str) -> Thinking,
    pub efforts: fn(&str) -> Vec<Effort>,
    pub sight: fn(&str) -> Sight,
}

pub(super) fn read(body: &[u8], known: Known) -> Result<Vec<RemoteModel>, Failure> {
    let list: List = serde_json::from_slice(body).map_err(|_| Failure::not_a_provider())?;
    let mut models: Vec<RemoteModel> = list
        .data
        .into_iter()
        .filter(|entry| entry.active && can_chat(&entry.id) && !entry.owned_by.contains("embed"))
        .map(|entry| RemoteModel {
            draws: false,
            thinking: (known.thinking)(&entry.id),
            efforts: (known.efforts)(&entry.id),
            sight: (known.sight)(&entry.id),
            id: entry.id,
            name: None,
            context_window: entry.context_window,
            longest_answer: None,
        })
        .collect();
    models.sort_by(|a, b| a.id.cmp(&b.id));
    Ok(models)
}

fn can_chat(id: &str) -> bool {
    let id = id.to_lowercase();
    !NOT_FOR_CHAT.iter().any(|part| id.contains(part))
}

#[cfg(test)]
mod tests {
    use super::*;

    const NOTHING: Known = Known {
        thinking: |_| Thinking::Never,
        efforts: |_| Vec::new(),
        sight: |_| Sight::Unknown,
    };

    #[test]
    fn only_models_you_can_talk_to_are_kept() {
        let body = br#"{"object":"list","data":[
            {"id":"whisper-large-v3","active":true,"context_window":448},
            {"id":"openai/gpt-oss-20b","active":true,"context_window":131072},
            {"id":"meta-llama/llama-prompt-guard-2-22m","active":true},
            {"id":"retired","active":false},
            {"id":"bge-m3","owned_by":"atomic-embedding"},
            {"id":"llama3.2:latest"}
        ]}"#;
        let models = read(body, NOTHING).unwrap();
        let ids: Vec<&str> = models.iter().map(|m| m.id.as_str()).collect();
        assert_eq!(ids, ["llama3.2:latest", "openai/gpt-oss-20b"]);
        assert_eq!(models[1].context_window, Some(131_072));
    }

    #[test]
    fn a_web_page_is_not_a_list_of_models() {
        assert!(matches!(read(b"<html>", NOTHING), Err(Failure::Refused(_))));
    }
}
