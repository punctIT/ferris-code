use common::{Effort, Sight, Thinking};
use serde::{Deserialize, Deserializer};

use crate::provider::{Failure, RemoteModel};

const ANSWERS_LATER: &str = ":batch";
const FOR_PICTURES: [&str; 2] = ["image", "banana"];

#[derive(Deserialize)]
struct List {
    data: Vec<Entry>,
}

#[derive(Deserialize)]
struct Entry {
    id: String,
    name: Option<String>,
    context_length: Option<u32>,
    #[serde(default)]
    architecture: Architecture,
    #[serde(default)]
    supported_parameters: Vec<String>,
    top_provider: Option<Served>,
    reasoning: Option<Reasoning>,
}

#[derive(Default, Deserialize)]
struct Architecture {
    #[serde(default)]
    input_modalities: Vec<String>,
}

#[derive(Deserialize)]
struct Served {
    max_completion_tokens: Option<u32>,
}

type Efforts = Option<Vec<String>>;

fn told<'de, D: Deserializer<'de>>(from: D) -> Result<Option<Efforts>, D::Error> {
    Efforts::deserialize(from).map(Some)
}

#[derive(Deserialize)]
struct Reasoning {
    #[serde(default, deserialize_with = "told")]
    supported_efforts: Option<Efforts>,
    #[serde(default)]
    mandatory: bool,
}

impl Entry {
    fn can(&self, what: &str) -> bool {
        self.supported_parameters.iter().any(|known| known == what)
    }

    fn thinking(&self) -> Thinking {
        let Some(reasoning) = &self.reasoning else {
            return if self.can("reasoning") {
                Thinking::Always
            } else {
                Thinking::Never
            };
        };
        if reasoning.mandatory {
            Thinking::Always
        } else {
            Thinking::Optional
        }
    }

    fn efforts(&self) -> Vec<Effort> {
        let reasoning = self.reasoning.as_ref();
        match reasoning.and_then(|reasoning| reasoning.supported_efforts.as_ref()) {
            Some(Some(names)) => Effort::known(names),
            Some(None) => Effort::between(Effort::Low, Effort::Max),
            None => Vec::new(),
        }
    }
}

pub(super) fn read(writing: &[u8], drawing: &[u8]) -> Result<Vec<RemoteModel>, Failure> {
    let list: List = serde_json::from_slice(writing).map_err(|_| Failure::not_a_provider())?;
    let painters = painters(drawing);
    let usable = |entry: &Entry| {
        let draws = painters.iter().any(|painter| painter.id == entry.id);
        entry.can("tools") && !entry.id.ends_with(ANSWERS_LATER) && !draws
    };
    let usable = list.data.into_iter().filter(usable);
    let mut models: Vec<RemoteModel> = usable
        .map(|entry| RemoteModel {
            thinking: entry.thinking(),
            efforts: entry.efforts(),
            sight: entry
                .architecture
                .input_modalities
                .iter()
                .any(|kind| kind == "image")
                .into(),
            longest_answer: entry.top_provider.and_then(|p| p.max_completion_tokens),
            name: entry.name.filter(|name| !name.trim().is_empty()),
            context_window: entry.context_length,
            id: entry.id,
            draws: false,
        })
        .collect();
    models.sort_by_cached_key(|model| model.name.as_ref().unwrap_or(&model.id).to_lowercase());
    models.extend(painters);
    Ok(models)
}

fn painters(body: &[u8]) -> Vec<RemoteModel> {
    let list: Option<List> = serde_json::from_slice(body).ok();
    let entries = list.into_iter().flat_map(|list| list.data);
    let usable = entries.filter(|entry| {
        let named = |part: &&str| entry.id.contains(part);
        FOR_PICTURES.iter().any(named) && !entry.id.ends_with(ANSWERS_LATER)
    });
    let models = usable.map(|entry| RemoteModel {
        name: entry.name.filter(|name| !name.trim().is_empty()),
        id: entry.id,
        context_window: None,
        longest_answer: None,
        thinking: Thinking::Never,
        efforts: Vec::new(),
        sight: Sight::Yes,
        draws: true,
    });
    models.collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_models_that_can_work_are_listed_by_name() {
        let body = br#"{"data":[
            {"id":"qwen/qwen3.8-27b","name":"Qwen: Qwen3.8 27B","context_length":262144,
             "architecture":{"input_modalities":["text","image"],"output_modalities":["text"]},
             "supported_parameters":["tools","reasoning"],"top_provider":{"max_completion_tokens":65536},
             "reasoning":{"supported_efforts":null,"default_enabled":true,"mandatory":false}},
            {"id":"anthropic/claude-opus-5.6","name":"Anthropic: Claude Opus 5.6","context_length":1000000,
             "architecture":{"input_modalities":["text"]},"supported_parameters":["tools"],
             "top_provider":{"max_completion_tokens":null},
             "reasoning":{"supported_efforts":["low","high"],"mandatory":true}},
            {"id":"poet/no-tools","name":"Poet","supported_parameters":["temperature"]},
            {"id":"qwen/qwen3.8-27b:batch","name":"Qwen: Qwen3.8 27B (batch)","supported_parameters":["tools"]},
            {"id":"some/plain","supported_parameters":["tools"]},
            {"id":"some/thinker","supported_parameters":["tools"],"reasoning":{"mandatory":true}}
        ]}"#;
        let drawing = br#"{"data":[
            {"id":"some/image-2","name":"Some: Image 2"},
            {"id":"some/image-2:batch"},
            {"id":"some/thinker"}
        ]}"#;
        let models = read(body, drawing).unwrap();
        let ids: Vec<&str> = models.iter().map(|m| m.id.as_str()).collect();
        let expected = [
            "anthropic/claude-opus-5.6",
            "qwen/qwen3.8-27b",
            "some/plain",
            "some/thinker",
            "some/image-2",
        ];
        assert_eq!(ids, expected);
        assert!(models[4].draws && !models[3].draws);
        assert_eq!(read(body, b"").unwrap().len(), 4);
        assert_eq!(models[0].thinking, Thinking::Always);
        assert_eq!(models[0].efforts, [Effort::Low, Effort::High]);
        assert_eq!(models[1].efforts.len(), 5);
        assert!(models[3].efforts.is_empty());
        assert_eq!(models[1].thinking, Thinking::Optional);
        assert_eq!(models[2].thinking, Thinking::Never);
        assert_eq!(models[3].thinking, Thinking::Always);
        assert_eq!((models[0].sight, models[1].sight), (Sight::No, Sight::Yes));
        assert_eq!(models[1].longest_answer, Some(65_536));
    }
}
