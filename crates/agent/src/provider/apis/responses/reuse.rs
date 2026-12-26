use std::collections::BTreeMap;
use std::sync::{Mutex, MutexGuard, PoisonError};

use serde::Deserialize;
use serde_json::{Value, json};

use crate::provider::Usage;
use crate::provider::apis::responses::models::is_new_enough;

pub(super) const MARK: &str = "prompt_cache_key";
const OPTIONS: &str = "prompt_cache_options";
const PLACE: &str = "prompt_cache_breakpoint";
const MOST_KNOWN: usize = 64;

static LAST: Mutex<BTreeMap<String, String>> = Mutex::new(BTreeMap::new());

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(super) enum Reuse {
    #[default]
    Asked,
    Marked,
    Plain,
}

impl Reuse {
    pub fn less(self, why: &str) -> Option<Self> {
        match self {
            Self::Asked if why.contains(MARK) => Some(Self::Plain),
            Self::Asked => Some(Self::Marked),
            Self::Marked if why.contains(MARK) => Some(Self::Plain),
            Self::Marked | Self::Plain => None,
        }
    }

    pub fn asks_of(self, model: &str) -> bool {
        self == Self::Asked && is_new_enough(model)
    }
}

pub(super) fn ask_for(reuse: Reuse, model: &str, mark: String, request: &mut Value) {
    if reuse.asks_of(model) {
        request[OPTIONS] = json!({ "mode": "implicit" });
        if let Some(last) = last().get(&mark) {
            request[OPTIONS]["comparison_response_id"] = last.as_str().into();
        }
        let first = request["input"].get_mut(0);
        if let Some(first) = first.filter(|first| first["role"] == "developer")
            && let Some(text) = first["content"].as_str()
        {
            let place = json!({ "mode": "explicit" });
            first["content"] = json!([{ "type": "input_text", "text": text, PLACE: place }]);
        }
    }
    if reuse != Reuse::Plain {
        request[MARK] = mark.into();
    }
}

pub(super) fn remember(mark: String, response: String) {
    let mut last = last();
    if last.len() >= MOST_KNOWN && !last.contains_key(&mark) {
        last.clear();
    }
    last.insert(mark, response);
}

fn last() -> MutexGuard<'static, BTreeMap<String, String>> {
    LAST.lock().unwrap_or_else(PoisonError::into_inner)
}

#[derive(Deserialize)]
pub(super) struct Diagnosis {
    #[serde(rename = "type")]
    kind: String,
    reason: Option<String>,
}

pub(super) fn why_not(usage: Usage, kept: Option<u32>, found: Option<Diagnosis>) -> Option<String> {
    if usage.reused > 0 || !usage.is_worth_reusing() {
        return None;
    }
    let kept = kept.map_or("unknown".into(), |kept| kept.to_string());
    let found = found.map_or("no diagnosis".into(), |found| match found.reason {
        Some(reason) => format!("{}, {reason}", found.kind),
        None => found.kind,
    });
    let sent = usage.sent;
    Some(format!(
        "nothing reused of {sent} tokens, kept for later: {kept}, {found}"
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn asked(reuse: Reuse, model: &str, mark: &str) -> Value {
        let mut request = json!({ "input": [
            { "role": "developer", "content": "Be brief." },
            { "role": "user", "content": "Hi" },
        ] });
        ask_for(reuse, model, mark.into(), &mut request);
        request
    }

    #[test]
    fn a_new_model_is_asked_to_keep_the_start_and_to_say_what_it_missed() {
        let first = asked(Reuse::Asked, "gpt-5.6-luna", "reuse-a");
        assert_eq!(first[MARK], "reuse-a");
        assert_eq!(first[OPTIONS], json!({ "mode": "implicit" }));
        let start = &first["input"][0]["content"][0];
        assert_eq!(start["text"], "Be brief.");
        assert_eq!(start[PLACE]["mode"], "explicit");
        assert_eq!(first["input"][1]["content"], "Hi");
        remember("reuse-a".into(), "resp_1".into());
        let second = asked(Reuse::Asked, "gpt-5.6-luna", "reuse-a");
        assert_eq!(second[OPTIONS]["comparison_response_id"], "resp_1");
        assert_eq!(first["input"], second["input"]);
        let other = asked(Reuse::Asked, "gpt-5.6-luna", "reuse-b");
        assert!(other[OPTIONS].get("comparison_response_id").is_none());
    }

    #[test]
    fn who_does_not_know_this_is_asked_plainly() {
        for (reuse, model) in [(Reuse::Asked, "gpt-5.5"), (Reuse::Marked, "gpt-5.6-luna")] {
            let request = asked(reuse, model, "reuse-c");
            assert!(request.get(OPTIONS).is_none() && request[MARK] == "reuse-c");
            assert_eq!(request["input"][0]["content"], "Be brief.");
        }
        assert!(asked(Reuse::Plain, "gpt-6-luna", "x").get(MARK).is_none());
        let refused = "Unsupported parameter";
        assert_eq!(Reuse::Asked.less(refused), Some(Reuse::Marked));
        assert_eq!(Reuse::Marked.less(refused), None);
        assert_eq!(Reuse::Marked.less(MARK), Some(Reuse::Plain));
    }

    #[test]
    fn it_says_why_only_when_something_was_lost() {
        let used = |sent, reused| Usage {
            sent,
            reused,
            answered: 5,
        };
        let missed = || Diagnosis {
            kind: "cache_miss".into(),
            reason: Some("tools_changed".into()),
        };
        assert!(why_not(used(300, 0), None, None).is_none());
        assert!(why_not(used(9000, 4000), None, Some(missed())).is_none());
        let why = why_not(used(9000, 0), Some(8000), Some(missed())).unwrap();
        assert!(why.contains("9000") && why.contains("8000"));
        assert!(why.ends_with("cache_miss, tools_changed"));
    }
}
