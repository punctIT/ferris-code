use common::{Task, TaskState};
use serde::Deserialize;
use serde_json::json;

use crate::provider::ToolSpec;
use crate::tools::clip;

pub const NAME: &str = "update_tasks";

const MOST: usize = 20;
const LONGEST: usize = 120;

#[derive(Deserialize)]
pub struct Input {
    tasks: Vec<Step>,
}

#[derive(Deserialize)]
struct Step {
    label: String,
    state: State,
}

#[derive(Clone, Copy, Deserialize)]
#[serde(rename_all = "lowercase")]
enum State {
    #[serde(alias = "todo")]
    Pending,
    #[serde(alias = "in_progress")]
    Active,
    #[serde(alias = "completed")]
    Done,
}

pub fn spec() -> ToolSpec {
    ToolSpec {
        name: NAME.into(),
        description: "Show the user your list of steps. Send it whole when it changes, with one active step and together with your next tools, never alone. The last step closes by itself.".into(),
        parameters: json!({
            "type": "object",
            "properties": {
                "tasks": {
                    "type": "array",
                    "items": {
                        "type": "object",
                        "properties": {
                            "label": { "type": "string", "description": "A few words" },
                            "state": { "type": "string", "enum": ["pending", "active", "done"] },
                        },
                        "required": ["label", "state"],
                    },
                },
            },
            "required": ["tasks"],
        }),
    }
}

pub fn in_words(steps: &[Task]) -> String {
    let steps = steps.iter().map(|step| {
        let state = match step.state {
            TaskState::Pending => "pending",
            TaskState::Active => "active",
            TaskState::Done => "done",
        };
        format!("{state}: {}", step.label)
    });
    steps.collect::<Vec<_>>().join("\n")
}

pub fn read(input: Input) -> Result<Vec<Task>, String> {
    let steps = input.tasks.into_iter().map(|step| Task {
        label: clip(step.label.trim(), LONGEST),
        state: match step.state {
            State::Pending => TaskState::Pending,
            State::Active => TaskState::Active,
            State::Done => TaskState::Done,
        },
    });
    let tasks: Vec<Task> = steps.filter(|task| !task.label.is_empty()).collect();
    match tasks.len() {
        0 => Err("The list has no steps.".into()),
        1..=MOST => Ok(tasks),
        _ => Err(format!("Keep the list to {MOST} steps.")),
    }
}
