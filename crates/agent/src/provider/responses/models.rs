use std::cmp::Reverse;
use std::collections::HashSet;

use common::Thinking;
use serde::Deserialize;

use crate::provider::{Failure, RemoteModel};

const LEAST_WINDOW: u32 = 128_000;
const FAMILIES: [&str; 3] = ["gpt-", "o3", "o4"];
const CAN_STOP_THINKING: [&str; 10] = [
    "gpt-5.1",
    "gpt-5.2",
    "gpt-5.4",
    "gpt-5.4-mini",
    "gpt-5.4-nano",
    "gpt-5.5",
    "gpt-5.6-sol",
    "gpt-6-luna",
    "gpt-6-sol",
    "gpt-6.1-terra",
];
const NOT_FOR_WORK: [&str; 13] = [
    "gpt-3",
    "gpt-4-",
    "audio",
    "chat",
    "image",
    "instruct",
    "live",
    "realtime",
    "research",
    "search",
    "transcribe",
    "translate",
    "tts",
];

#[derive(Deserialize)]
struct List {
    data: Vec<Entry>,
}

#[derive(Deserialize)]
struct Entry {
    id: String,
    #[serde(default)]
    created: u64,
}

pub(super) fn read(body: &[u8]) -> Result<Vec<RemoteModel>, Failure> {
    let list: List = serde_json::from_slice(body).map_err(|_| Failure::not_a_provider())?;
    let mut entries = list.data;
    let known: HashSet<String> = entries.iter().map(|entry| entry.id.clone()).collect();
    let repeated = |id: &str| undated(id).is_some_and(|id| known.contains(id));
    entries.retain(|entry| can_work(&entry.id) && !repeated(&entry.id));
    entries.sort_by(|a, b| (Reverse(a.created), &a.id).cmp(&(Reverse(b.created), &b.id)));
    let models = entries.into_iter().map(|entry| RemoteModel {
        thinking: thinking(&entry.id),
        id: entry.id,
        name: None,
        context_window: Some(LEAST_WINDOW),
        longest_answer: None,
    });
    Ok(models.collect())
}

fn can_work(id: &str) -> bool {
    id != "gpt-4"
        && FAMILIES.iter().any(|family| id.starts_with(family))
        && !NOT_FOR_WORK.iter().any(|part| id.contains(part))
}

fn thinking(id: &str) -> Thinking {
    let name = undated(id).unwrap_or(id);
    if CAN_STOP_THINKING.contains(&name) {
        Thinking::Optional
    } else if name.starts_with("gpt-4") {
        Thinking::Never
    } else if name.ends_with("-pro") {
        Thinking::Always
    } else {
        Thinking::Reducible
    }
}

fn undated(id: &str) -> Option<&str> {
    const DATE: usize = "-2026-01-31".len();
    let (name, date) = id.split_at_checked(id.len().checked_sub(DATE)?)?;
    let mut parts = date.strip_prefix('-')?.split('-');
    let mut number = |length: usize| {
        let part = parts.next()?;
        (part.len() == length && part.bytes().all(|b| b.is_ascii_digit())).then_some(())
    };
    number(4).and(number(2)).and(number(2))?;
    Some(name)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_newest_models_that_can_work_come_first() {
        let body = br#"{"object":"list","data":[
            {"id":"gpt-4o","created":10},
            {"id":"gpt-5.5","created":30},
            {"id":"gpt-5.5-2026-04-23","created":31},
            {"id":"gpt-6.3-astra","created":50},
            {"id":"gpt-6-nova-2026-09-01","created":40},
            {"id":"gpt-4","created":1},
            {"id":"gpt-3.5-turbo","created":1},
            {"id":"gpt-realtime-2","created":60},
            {"id":"gpt-image-2","created":60},
            {"id":"text-embedding-3-large","created":5},
            {"id":"sora-2","created":5}
        ]}"#;
        let models = read(body).unwrap();
        let ids: Vec<&str> = models.iter().map(|m| m.id.as_str()).collect();
        let expected = [
            "gpt-6.3-astra",
            "gpt-6-nova-2026-09-01",
            "gpt-5.5",
            "gpt-4o",
        ];
        assert_eq!(ids, expected);
        assert_eq!(models[0].context_window, Some(LEAST_WINDOW));
        assert!(matches!(read(b"<html>"), Err(Failure::Refused(_))));
    }

    #[test]
    fn it_knows_which_models_can_stop_thinking() {
        assert_eq!(thinking("gpt-5.5-2026-04-23"), Thinking::Optional);
        assert_eq!(thinking("gpt-6-luna"), Thinking::Optional);
        for id in ["gpt-6.2-sol", "gpt-6.3-astra", "o4-mini"] {
            assert_eq!(thinking(id), Thinking::Reducible, "{id}");
        }
        assert_eq!(thinking("gpt-5.5-pro"), Thinking::Always);
        assert_eq!(thinking("gpt-4.1"), Thinking::Never);
    }

    #[test]
    fn only_a_whole_date_is_a_date() {
        assert_eq!(undated("gpt-5.5-2026-04-23"), Some("gpt-5.5"));
        for id in ["gpt-5.5", "o3", "gpt-5.4-mini-latest", "gpt-5-20x6-04-23"] {
            assert_eq!(undated(id), None);
        }
    }
}
