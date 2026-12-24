use std::collections::HashSet;

use common::{Effort, Thinking};
use serde::Deserialize;

use crate::provider::{Failure, RemoteModel};

const CAN_STOP_THINKING: [&str; 2] = ["mistral-small", "mistral-medium"];
const UP_TO_HIGH: &str = "mistral-large";
const LOW_HIGH_MAX: &str = "zai-glm";

#[derive(Deserialize)]
struct List {
    data: Vec<Entry>,
}

#[derive(Deserialize)]
struct Entry {
    id: String,
    name: Option<String>,
    #[serde(default)]
    capabilities: Capabilities,
    max_context_length: Option<u32>,
}

#[derive(Default, Deserialize)]
#[serde(default)]
struct Capabilities {
    completion_chat: bool,
    function_calling: bool,
    vision: bool,
    reasoning: bool,
}

pub(super) fn read(body: &[u8]) -> Result<Vec<RemoteModel>, Failure> {
    let list: List = serde_json::from_slice(body).map_err(|_| Failure::not_a_provider())?;
    let ids: HashSet<String> = list.data.iter().map(|entry| entry.id.clone()).collect();
    let is_another_name = |entry: &Entry| {
        let name = entry.name.as_ref().filter(|name| **name != entry.id);
        name.is_some_and(|name| ids.contains(name))
    };
    let mut seen = HashSet::new();
    let mut models: Vec<RemoteModel> = list
        .data
        .iter()
        .filter(|entry| entry.capabilities.completion_chat && entry.capabilities.function_calling)
        .filter(|entry| !is_another_name(entry) && seen.insert(&entry.id))
        .map(|entry| RemoteModel {
            draws: false,
            id: entry.id.clone(),
            name: None,
            context_window: entry.max_context_length,
            longest_answer: None,
            thinking: thinking(&entry.id, entry.capabilities.reasoning),
            efforts: efforts(&entry.id, entry.capabilities.reasoning),
            sight: entry.capabilities.vision.into(),
        })
        .collect();
    models.sort_by(|a, b| a.id.cmp(&b.id));
    Ok(models)
}

fn thinking(id: &str, thinks: bool) -> Thinking {
    if !thinks {
        Thinking::Never
    } else if CAN_STOP_THINKING.iter().any(|start| id.starts_with(start)) {
        Thinking::Optional
    } else {
        Thinking::Always
    }
}

fn efforts(id: &str, thinks: bool) -> Vec<Effort> {
    if thinks && id.starts_with(UP_TO_HIGH) {
        Effort::between(Effort::Low, Effort::High)
    } else if thinks && id.starts_with(LOW_HIGH_MAX) {
        vec![Effort::Low, Effort::High, Effort::Max]
    } else {
        Vec::new()
    }
}

#[cfg(test)]
mod tests {
    use common::Sight;

    use super::*;

    #[test]
    fn each_model_is_listed_once_under_its_own_name() {
        let entry = |id: &str, name: &str, works: bool| {
            format!(
                r#"{{"id":"{id}","object":"model","name":"{name}","aliases":["x"],"max_context_length":262144,"type":"base",
                "capabilities":{{"completion_chat":true,"function_calling":{works},"vision":true,"reasoning":true,"ocr":false}}}}"#
            )
        };
        let entries = [
            entry("mistral-small-latest", "mistral-small-2603", true),
            entry("mistral-small-2603", "mistral-small-2603", true),
            entry("mistral-large-4-0", "mistral-large-4-0", true),
            entry("mistral-large-4-0", "mistral-large-4-0", true),
            entry("mistral-ocr", "mistral-ocr", false),
            entry("codestral-latest", "codestral-2612", true),
            r#"{"id":"mistral-embed"}"#.into(),
        ];
        let body = format!(r#"{{"object":"list","data":[{}]}}"#, entries.join(","));
        let models = read(body.as_bytes()).unwrap();
        let ids: Vec<&str> = models.iter().map(|m| m.id.as_str()).collect();
        let expected = [
            "codestral-latest",
            "mistral-large-4-0",
            "mistral-small-2603",
        ];
        assert_eq!(ids, expected);
        assert_eq!(models[1].thinking, Thinking::Always);
        assert_eq!(models[1].efforts.len(), 3);
        assert!(models[2].efforts.is_empty());
        assert_eq!(models[2].thinking, Thinking::Optional);
        assert_eq!(models[2].sight, Sight::Yes);
        assert_eq!(models[2].context_window, Some(262_144));
        assert_eq!(thinking("magistral-medium-2509", true), Thinking::Always);
    }
}
