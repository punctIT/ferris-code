use common::{Effort, Sight, Thinking};
use serde::Deserialize;
use serde_json::Value;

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
#[serde(untagged)]
enum List {
    Wrapped { data: Vec<Entry> },
    Bare(Vec<Entry>),
}

impl List {
    fn entries(self) -> Vec<Entry> {
        match self {
            Self::Wrapped { data } | Self::Bare(data) => data,
        }
    }
}

#[derive(Deserialize)]
struct Entry {
    id: String,
    #[serde(default = "yes")]
    active: bool,
    #[serde(default)]
    context_window: Value,
    #[serde(default)]
    context_length: Value,
    #[serde(default)]
    max_model_len: Value,
    #[serde(default)]
    owned_by: Value,
}

impl Entry {
    fn window(&self) -> Option<u32> {
        let sizes = [
            &self.context_window,
            &self.context_length,
            &self.max_model_len,
        ];
        let size = sizes.into_iter().find_map(Value::as_u64)?;
        u32::try_from(size).ok().filter(|size| *size > 0)
    }

    fn embeds(&self) -> bool {
        let owner = self.owned_by.as_str();
        owner.is_some_and(|owner| owner.contains("embed"))
    }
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
        .entries()
        .into_iter()
        .filter(|entry| entry.active && can_chat(&entry.id) && !entry.embeds())
        .map(|entry| RemoteModel {
            draws: false,
            thinking: (known.thinking)(&entry.id),
            efforts: (known.efforts)(&entry.id),
            sight: (known.sight)(&entry.id),
            context_window: entry.window(),
            id: entry.id,
            name: None,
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
    fn lists_are_read_however_they_are_written() {
        let body = br#"[
            {"id":"a","context_length":32000,"owned_by":null},
            {"id":"b","max_model_len":8192,"context_window":"big"},
            {"id":"c","context_window":0}
        ]"#;
        let models = read(body, NOTHING).unwrap();
        let sizes: Vec<_> = models.iter().map(|m| m.context_window).collect();
        assert_eq!(sizes, [Some(32_000), Some(8192), None]);
    }

    #[test]
    fn a_web_page_is_not_a_list_of_models() {
        assert!(matches!(read(b"<html>", NOTHING), Err(Failure::Refused(_))));
    }
}
