use common::{Effort, Sight, Thinking};
use serde::Deserialize;

use crate::provider::{Failure, RemoteModel};

#[derive(Deserialize)]
struct List {
    data: Vec<Entry>,
}

#[derive(Deserialize)]
struct Entry {
    id: String,
    name: Option<String>,
    context_window: Option<u32>,
    max_output_tokens: Option<u32>,
    input_modalities: Option<Vec<String>>,
    effort: Option<Levels>,
}

#[derive(Deserialize)]
struct Levels {
    #[serde(default)]
    supported_levels: Vec<String>,
}

pub(super) fn read(body: &[u8]) -> Result<Vec<RemoteModel>, Failure> {
    let list: List = serde_json::from_slice(body).map_err(|_| Failure::not_a_provider())?;
    let models = list.data.into_iter().map(|entry| RemoteModel {
        draws: false,
        thinking: match &entry.effort {
            Some(_) => Thinking::Optional,
            None => Thinking::Never,
        },
        efforts: entry
            .effort
            .map(|effort| Effort::known(&effort.supported_levels))
            .unwrap_or_default(),
        sight: match entry.input_modalities {
            Some(kinds) => kinds.iter().any(|kind| kind == "image").into(),
            None => Sight::Unknown,
        },
        name: entry.name.filter(|name| !name.trim().is_empty()),
        id: entry.id,
        context_window: entry.context_window,
        longest_answer: entry.max_output_tokens,
    });
    Ok(models.collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_list_says_what_each_model_can_do() {
        let body = br#"{"object":"list","data":[
            {"id":"deepseek-flash","name":"DeepSeek Flash","context_window":1000000,"max_output_tokens":384000,
             "input_modalities":["text","image"],"effort":{"supported_levels":["low","high","max"],"default_level":"high"}},
            {"id":"deepseek-old","object":"model","owned_by":"deepseek"}
        ]}"#;
        let models = read(body).unwrap();
        assert_eq!(models[0].name.as_deref(), Some("DeepSeek Flash"));
        assert_eq!(models[0].context_window, Some(1_000_000));
        assert_eq!(models[0].thinking, Thinking::Optional);
        let levels = [Effort::Low, Effort::High, Effort::Max];
        assert_eq!(models[0].efforts, levels);
        assert!(models[1].efforts.is_empty());
        assert_eq!(models[0].sight, Sight::Yes);
        assert_eq!(models[1].thinking, Thinking::Never);
        assert_eq!(models[1].sight, Sight::Unknown);
        assert!(matches!(read(b"<html>"), Err(Failure::Refused(_))));
    }
}
