use std::cmp::Reverse;
use std::collections::HashSet;

use common::{Effort, Sight, Thinking};
use serde::Deserialize;

use crate::provider::{Failure, RemoteModel};

pub(super) const LEAST_WINDOW: u32 = 128_000;
const FAMILIES: [&str; 3] = ["gpt-", "o3", "o4"];
const FOR_PICTURES: &str = "gpt-image-";
const CAN_STOP_THINKING: [&str; 12] = [
    "gpt-5.1",
    "gpt-5.2",
    "gpt-5.4",
    "gpt-5.4-mini",
    "gpt-5.4-nano",
    "gpt-5.5",
    "gpt-5.6-luna",
    "gpt-5.6-sol",
    "gpt-5.6-terra",
    "gpt-6-luna",
    "gpt-6-sol",
    "gpt-6.1-terra",
];
const UP_TO_XHIGH: [&str; 3] = ["gpt-5.2", "gpt-5.4", "gpt-5.5"];
const UP_TO_MAX: [&str; 2] = ["gpt-5.6", "gpt-6"];
const LEAST_IS_MEDIUM: &str = "-pro";
const BLIND: &str = "o3-mini";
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
    entries.retain(|entry| (can_work(&entry.id) || draws(&entry.id)) && !repeated(&entry.id));
    entries
        .sort_by_cached_key(|entry| (draws(&entry.id), Reverse(entry.created), entry.id.clone()));
    let models = entries.into_iter().map(|entry| RemoteModel {
        thinking: thinking(&entry.id),
        efforts: efforts(&entry.id),
        sight: sight(&entry.id),
        draws: draws(&entry.id),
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

fn draws(id: &str) -> bool {
    id.starts_with(FOR_PICTURES)
}

pub(super) fn thinking(id: &str) -> Thinking {
    let name = undated(id).unwrap_or(id);
    if draws(id) {
        return Thinking::Never;
    }
    if CAN_STOP_THINKING.contains(&name) {
        Thinking::Optional
    } else if name.starts_with("gpt-4") {
        Thinking::Never
    } else {
        Thinking::Always
    }
}

pub(super) fn efforts(id: &str) -> Vec<Effort> {
    let name = undated(id).unwrap_or(id);
    let one_of = |known: &[&str]| known.iter().any(|start| name.starts_with(start));
    if thinking(id) == Thinking::Never {
        return Vec::new();
    }
    let most = if one_of(&UP_TO_MAX) {
        Effort::Max
    } else if one_of(&UP_TO_XHIGH) {
        Effort::XHigh
    } else {
        Effort::High
    };
    let least = match name.ends_with(LEAST_IS_MEDIUM) {
        true if most == Effort::High => return Vec::new(),
        true => Effort::Medium,
        false => Effort::Low,
    };
    Effort::between(least, most)
}

pub(super) fn is_new_enough(id: &str) -> bool {
    UP_TO_MAX.iter().any(|start| id.starts_with(start))
}

pub(super) fn sight(id: &str) -> Sight {
    (!id.starts_with(BLIND)).into()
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
            "gpt-image-2",
        ];
        assert_eq!(ids, expected);
        assert!(models[4].draws && !models[3].draws);
        assert_eq!(models[0].context_window, Some(LEAST_WINDOW));
        assert!(matches!(read(b"<html>"), Err(Failure::Refused(_))));
    }

    #[test]
    fn it_knows_which_models_can_stop_thinking() {
        assert_eq!(thinking("gpt-5.5-2026-04-23"), Thinking::Optional);
        assert_eq!(thinking("gpt-6-luna"), Thinking::Optional);
        for id in ["gpt-6.2-sol", "gpt-6.3-astra", "o4-mini"] {
            assert_eq!(thinking(id), Thinking::Always, "{id}");
        }
        assert_eq!(thinking("gpt-5.5-pro"), Thinking::Always);
        assert_eq!(thinking("gpt-4.1"), Thinking::Never);
    }

    #[test]
    fn it_knows_how_hard_each_model_can_think() {
        let range = |id| {
            let efforts = efforts(id);
            (efforts.first().copied(), efforts.last().copied())
        };
        let from_to = |least, most| (Some(least), Some(most));
        let low = Effort::Low;
        assert_eq!(range("gpt-6.3-astra"), from_to(low, Effort::Max));
        assert_eq!(range("gpt-5.6-terra"), from_to(low, Effort::Max));
        assert_eq!(range("gpt-5.5-2026-04-23"), from_to(low, Effort::XHigh));
        assert_eq!(range("gpt-5.4-pro"), from_to(Effort::Medium, Effort::XHigh));
        assert_eq!(range("o4-mini"), from_to(low, Effort::High));
        assert_eq!(range("gpt-4.1"), (None, None));
        assert_eq!(range("o3-pro"), (None, None));
    }

    #[test]
    fn only_a_whole_date_is_a_date() {
        assert_eq!(undated("gpt-5.5-2026-04-23"), Some("gpt-5.5"));
        for id in ["gpt-5.5", "o3", "gpt-5.4-mini-latest", "gpt-5-20x6-04-23"] {
            assert_eq!(undated(id), None);
        }
    }
}
