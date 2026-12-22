use common::SubagentKind;
use serde::Deserialize;
use serde_json::json;

use crate::provider::{Call, ToolSpec};
use crate::tools::{clip, input};

pub const NAME: &str = "spawn_agent";

const LONGEST_TITLE: usize = 80;
const LONGEST_TASK: usize = 8000;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Errand {
    pub kind: SubagentKind,
    pub title: String,
    pub task: String,
    pub model: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct SpawnAgent {
    pub kind: String,
    pub title: String,
    pub task: String,
}

pub fn spec(kinds: &[String]) -> ToolSpec {
    let known = |name: &str| kinds.iter().any(|kind| kind == name);
    let what = match (known("explore"), known("general")) {
        (true, true) => "explore only looks, general also changes files and runs commands",
        (true, false) => "explore only looks",
        (false, true) => "general changes files and runs commands",
        (false, false) => "the agent to send",
    };
    ToolSpec {
        name: NAME.into(),
        description: "Send an agent to do a separate piece of work. It knows only the task you write, and only its report comes back, so your context stays small. Good for searching through many files. Do small things yourself. Call it several times in one answer for pieces that don't depend on each other.".into(),
        parameters: json!({
            "type": "object",
            "properties": {
                "kind": { "type": "string", "enum": kinds, "description": what },
                "title": { "type": "string", "description": "3 to 6 words for the user" },
                "task": {
                    "type": "string",
                    "description": "All it needs to know: what to find or do, where, what to report",
                },
            },
            "required": ["kind", "title", "task"],
        }),
    }
}

impl SpawnAgent {
    pub fn read(call: &Call) -> Result<Self, String> {
        let asked: Self = input(call)?;
        let task = asked.task.trim();
        if task.is_empty() {
            return Err("The task is empty. Write what the agent has to do.".into());
        }
        if task.len() > LONGEST_TASK {
            return Err("The task is too long. Keep what the agent needs.".into());
        }
        let title = asked.title.split_whitespace().collect::<Vec<_>>();
        let title = if title.is_empty() {
            task.lines().next().unwrap_or_default().to_owned()
        } else {
            title.join(" ")
        };
        Ok(Self {
            kind: asked.kind,
            title: clip(&title, LONGEST_TITLE),
            task: task.to_owned(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(input: &serde_json::Value) -> Result<SpawnAgent, String> {
        SpawnAgent::read(&Call {
            id: "1".into(),
            name: NAME.into(),
            arguments: input.to_string(),
        })
    }

    #[test]
    fn an_errand_always_has_a_title_and_a_task() {
        let errand = json!({ "kind": "explore", "title": " Find\n it ", "task": " Look. " });
        let errand = read(&errand).unwrap();
        assert_eq!(
            (errand.title.as_str(), errand.task.as_str()),
            ("Find it", "Look.")
        );
        let nameless = json!({ "kind": "general", "title": "", "task": "Fix it\nnow" });
        assert_eq!(read(&nameless).unwrap().title, "Fix it");
        let empty = json!({ "kind": "general", "title": "Fix", "task": " " });
        assert!(read(&empty).unwrap_err().contains("empty"));
        let unclear = json!({ "title": "Fix", "task": "Fix it" });
        assert!(read(&unclear).unwrap_err().contains("Wrong input"));
    }
}
