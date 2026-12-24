use serde::Deserialize;
use serde_json::{Value, json};

use crate::provider::{Call, ToolSpec};
use crate::subagent::NewTask;
use crate::tools::action::input;

pub const NAME: &str = "share_tasks";

const LONGEST_TASK: usize = 4000;
const LONGEST_ABOUT: usize = 8000;

const ABOUT: &str = "Put pieces of work on a list that agents share. The app starts the agents, each takes the next free task by itself until none is left, and you get what came out of all. Better than spawn_agent for more than 3 pieces, for pieces that wait for others, or when the user asks for many agents or a list. With no tasks, they go on with what is left.";

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ShareTasks {
    pub tasks: Vec<NewTask>,
    pub agents: Option<usize>,
    pub kind: Option<String>,
    pub model: Option<String>,
    pub about: Option<String>,
}

#[derive(Deserialize)]
struct Input {
    #[serde(default)]
    tasks: Vec<Item>,
    #[serde(default)]
    agents: Value,
    #[serde(default)]
    kind: Option<String>,
    #[serde(default)]
    model: Option<String>,
    #[serde(default)]
    about: Option<String>,
}

#[derive(Deserialize)]
#[serde(untagged)]
enum Item {
    Plain(String),
    Whole {
        #[serde(alias = "text", alias = "description")]
        task: String,
        #[serde(default)]
        title: Option<String>,
        #[serde(default)]
        after: Value,
        #[serde(default)]
        agent: Option<String>,
    },
}

pub fn spec(kinds: &[String]) -> ToolSpec {
    ToolSpec {
        name: NAME.into(),
        description: ABOUT.into(),
        parameters: json!({
            "type": "object",
            "properties": {
                "tasks": {
                    "type": "array",
                    "items": {
                        "type": "object",
                        "properties": {
                            "task": { "type": "string", "description": "All it takes to do it, its name on the first line" },
                            "after": { "type": "array", "items": { "type": "integer" }, "description": "Numbers of the tasks that have to be done first. The first task is 1" },
                            "agent": { "type": "string", "description": "Only if one certain agent has to do it: its title" },
                        },
                        "required": ["task"],
                    },
                },
                "about": { "type": "string", "description": "What all of them need to know" },
                "agents": { "type": "integer", "description": "How many at once, if the user says it" },
                "kind": { "type": "string", "enum": kinds },
                "model": { "type": "string", "description": "As in spawn_agent" },
            },
        }),
    }
}

fn numbers(value: &Value) -> Vec<u32> {
    match value {
        Value::Array(several) => several.iter().flat_map(numbers).collect(),
        Value::Number(number) => {
            let number = number.as_u64().and_then(|n| u32::try_from(n).ok());
            number.into_iter().collect()
        }
        Value::String(text) => {
            let words = text.split(|c: char| !c.is_ascii_digit());
            words.filter_map(|word| word.parse().ok()).collect()
        }
        _ => Vec::new(),
    }
}

fn said(text: Option<String>) -> Option<String> {
    let text = text.map(|text| text.trim().to_owned());
    text.filter(|text| !text.is_empty())
}

impl Item {
    fn read(self) -> NewTask {
        match self {
            Self::Plain(text) => NewTask {
                text,
                ..NewTask::default()
            },
            Self::Whole {
                task,
                title,
                after,
                agent,
            } => NewTask {
                text: match said(title).filter(|title| !task.trim().starts_with(title)) {
                    Some(title) => format!("{title}\n{task}"),
                    None => task,
                },
                after: numbers(&after),
                only: agent,
            },
        }
    }
}

impl ShareTasks {
    pub fn read(call: &Call) -> Result<Self, String> {
        let asked: Input = input(call)?;
        let mut tasks: Vec<NewTask> = asked.tasks.into_iter().map(Item::read).collect();
        for (task, number) in tasks.iter_mut().zip(1..) {
            task.text = task.text.trim().to_owned();
            if task.text.is_empty() {
                return Err(format!(
                    "Task {number} is empty. Write what has to be done."
                ));
            }
            if task.text.len() > LONGEST_TASK {
                return Err(format!(
                    "Task {number} is too long. Put what all of them need in about."
                ));
            }
        }
        let about = said(asked.about);
        if about
            .as_ref()
            .is_some_and(|text| text.len() > LONGEST_ABOUT)
        {
            return Err("What you say in about is too long. Keep what they need.".into());
        }
        let agents = numbers(&asked.agents).first().map(|count| *count as usize);
        Ok(Self {
            tasks,
            agents: agents.filter(|count| *count > 0),
            kind: said(asked.kind),
            model: said(asked.model),
            about,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(input: &Value) -> Result<ShareTasks, String> {
        ShareTasks::read(&Call {
            id: "1".into(),
            name: NAME.into(),
            arguments: input.to_string(),
        })
    }

    #[test]
    fn a_list_is_understood_in_many_shapes() {
        let list = json!({ "tasks": [
            " Write the page ",
            { "task": "Write the style" },
            { "title": "Test", "task": "Open the page", "after": [1, "2"], "agent": "QA" },
            { "text": "Ship it", "after": "3", "agent": null },
        ], "agents": "4", "about": " A shop ", "model": " " });
        let read = read(&list).unwrap();
        let texts: Vec<&str> = read.tasks.iter().map(|task| &*task.text).collect();
        assert_eq!(
            texts,
            [
                "Write the page",
                "Write the style",
                "Test\nOpen the page",
                "Ship it"
            ]
        );
        assert_eq!(
            (&read.tasks[2].after[..], &read.tasks[3].after[..]),
            (&[1, 2][..], &[3][..])
        );
        assert_eq!(read.tasks[2].only.as_deref(), Some("QA"));
        assert_eq!((read.agents, read.model), (Some(4), None));
        assert_eq!(read.about.as_deref(), Some("A shop"));
    }

    #[test]
    fn a_list_that_says_nothing_is_sent_back() {
        assert_eq!(read(&json!({})), Ok(ShareTasks::default()));
        let empty = read(&json!({ "tasks": ["Write", " "] })).unwrap_err();
        assert!(empty.starts_with("Task 2 is empty"));
        let long = read(&json!({ "tasks": ["x".repeat(LONGEST_TASK + 1)] })).unwrap_err();
        assert!(long.contains("too long"));
        assert!(
            read(&json!({ "tasks": 3 }))
                .unwrap_err()
                .contains("Wrong input")
        );
    }
}
