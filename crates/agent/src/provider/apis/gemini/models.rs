use common::{Effort, Sight, Thinking};
use serde::Deserialize;

use crate::provider::{Failure, RemoteModel};

const CAN_STOP_THINKING: &str = "gemini-2.5-flash";
const FROM_MINIMAL: [&str; 5] = [
    "gemini-3-flash",
    "gemini-3.1-flash-lite",
    "gemini-3.5-flash-lite",
    "gemini-3.6-flash",
    "gemini-helium",
];
const UP_TO_XHIGH: [&str; 3] = ["gemini-4-hydrogen", "gemini-4-neon", "gemini-helium"];
const WITHOUT_MEDIUM: &str = "gemini-3-pro";
const FOR_PICTURES: [&str; 2] = ["image", "banana"];
const NOT_FOR_WORK: [&str; 7] = [
    "audio",
    "computer-use",
    "embedding",
    "live",
    "robotics",
    "translate",
    "tts",
];

#[derive(Deserialize)]
struct List {
    models: Vec<Entry>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Entry {
    name: String,
    display_name: Option<String>,
    input_token_limit: Option<u32>,
    output_token_limit: Option<u32>,
    #[serde(default)]
    supported_generation_methods: Vec<String>,
    #[serde(default)]
    thinking: bool,
}

pub(super) fn read(body: &[u8]) -> Result<Vec<RemoteModel>, Failure> {
    let list: List = serde_json::from_slice(body).map_err(|_| Failure::not_a_provider())?;
    let models = list.models.into_iter().filter_map(|entry| {
        let id = entry.name.strip_prefix("models/").unwrap_or(&entry.name);
        let answers = |method: &String| method == "generateContent";
        let draws = FOR_PICTURES.iter().any(|part| id.contains(part));
        let thinks = entry.thinking && !draws;
        let usable = id.starts_with("gemini-")
            && !NOT_FOR_WORK.iter().any(|part| id.contains(part))
            && (draws || entry.supported_generation_methods.iter().any(answers));
        usable.then(|| RemoteModel {
            id: id.to_owned(),
            name: entry.display_name.filter(|name| !name.trim().is_empty()),
            context_window: entry.input_token_limit,
            longest_answer: entry.output_token_limit,
            thinking: thinking(id, thinks),
            efforts: efforts(id, thinks),
            sight: Sight::Yes,
            draws,
        })
    });
    let mut models: Vec<RemoteModel> = models.collect();
    models.sort_by(|a, b| (a.draws, &b.id).cmp(&(b.draws, &a.id)));
    Ok(models)
}

fn thinking(id: &str, thinks: bool) -> Thinking {
    if id.starts_with(CAN_STOP_THINKING) {
        Thinking::Optional
    } else if thinks {
        Thinking::Always
    } else {
        Thinking::Never
    }
}

fn efforts(id: &str, thinks: bool) -> Vec<Effort> {
    if thinking(id, thinks) == Thinking::Never {
        return Vec::new();
    }
    let one_of = |known: &[&str]| known.iter().any(|start| id.starts_with(start));
    let least = if one_of(&FROM_MINIMAL) {
        Effort::Minimal
    } else {
        Effort::Low
    };
    let most = if one_of(&UP_TO_XHIGH) {
        Effort::XHigh
    } else {
        Effort::High
    };
    let mut efforts = Effort::between(least, most);
    if id.starts_with(WITHOUT_MEDIUM) {
        efforts.retain(|effort| *effort != Effort::Medium);
    }
    efforts
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_newest_models_that_can_work_come_first() {
        let body = br#"{"models":[
            {"name":"models/gemini-3.8-flash","displayName":"Gemini 3.8 Flash",
             "thinking":true,"inputTokenLimit":1048576,"outputTokenLimit":65536,
             "supportedGenerationMethods":["generateContent","countTokens"]},
            {"name":"models/gemini-4-neon","displayName":"Gemini Neon",
             "supportedGenerationMethods":["generateContent"]},
            {"name":"models/gemini-3-pro-image","supportedGenerationMethods":["generateContent"]},
            {"name":"models/gemini-nano-banana-3","thinking":true,"supportedGenerationMethods":[]},
            {"name":"models/gemini-embedding-2","supportedGenerationMethods":["embedContent"]},
            {"name":"models/veo-4","supportedGenerationMethods":["predictLongRunning"]}
        ]}"#;
        let models = read(body).unwrap();
        let ids: Vec<&str> = models.iter().map(|m| m.id.as_str()).collect();
        assert_eq!(
            ids,
            [
                "gemini-4-neon",
                "gemini-3.8-flash",
                "gemini-nano-banana-3",
                "gemini-3-pro-image"
            ]
        );
        let draws: Vec<bool> = models.iter().map(|m| m.draws).collect();
        assert_eq!(draws, [false, false, true, true]);
        assert_eq!(models[2].thinking, Thinking::Never);
        assert_eq!(models[1].name.as_deref(), Some("Gemini 3.8 Flash"));
        assert_eq!(models[1].context_window, Some(1_048_576));
        assert_eq!(models[1].longest_answer, Some(65_536));
        assert_eq!(models[1].thinking, Thinking::Always);
        let up_to_high = [Effort::Low, Effort::Medium, Effort::High];
        assert_eq!(models[1].efforts, up_to_high);
        assert!(models[0].efforts.is_empty());
        assert_eq!(models[0].thinking, Thinking::Never);
        let flash = thinking("gemini-2.5-flash-lite", true);
        assert_eq!(flash, Thinking::Optional);
        assert_eq!(thinking("gemini-2.5-pro", true), Thinking::Always);
        let helium = efforts("gemini-helium", true);
        assert_eq!(helium, Effort::between(Effort::Minimal, Effort::XHigh));
        let pro = efforts("gemini-3-pro-preview", true);
        assert_eq!(pro, [Effort::Low, Effort::High]);
        assert!(matches!(read(b"<html>"), Err(Failure::Refused(_))));
    }
}
