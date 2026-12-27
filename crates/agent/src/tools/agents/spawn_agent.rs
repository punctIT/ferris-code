use common::{Effort, SubagentKind};
use serde::Deserialize;
use serde_json::json;

use crate::provider::{Call, ToolSpec};
use crate::tools::action::input;
use crate::tools::clip;

pub const NAME: &str = "spawn_agent";

const LONGEST_TITLE: usize = 80;
const LONGEST_TASK: usize = 8000;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Errand {
    pub kind: SubagentKind,
    pub title: String,
    pub task: String,
    pub model: Option<String>,
    pub asked_model: Option<String>,
    pub effort: Option<Effort>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub enum OtherModels {
    #[default]
    None,
    Locked,
    These(String),
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct SpawnAgent {
    pub kind: String,
    pub title: String,
    pub task: String,
    #[serde(default)]
    pub model: Option<String>,
}

const WORKS_NOW: &str = "Start an agent (a subagent) that works now, beside you. When the user asks for agents, use it at once, also for a small test. Else use it for separate work, such as searching through many files, and do small things yourself. It knows only the task you write, and only its report comes back.";
const IN_A_TEAM: &str = " They work at the same time, each with its own files, and are a team: they know each other by title and talk with tell_agent, never through files; /team shows the user what they write. When they need each other, start all of them and write in each task what to tell whom, by title.";
const ONLY_LOOKS: &str = "Send an agent that looks something up for your plan, such as searching through many files. It changes nothing, and only its report comes back. The agents that do the work start after the user says yes to the plan: say in the plan who does what.";
const LOCKED: &str = " Agents here work only with the model of this conversation. If the user asks for another one, tell them that Settings > Agents can allow it.";

pub fn spec(kinds: &[String], models: &OtherModels, only_plans: bool, in_a_team: bool) -> ToolSpec {
    let known = |name: &str| kinds.iter().any(|kind| kind == name);
    let what = match (known("explore"), known("general")) {
        (true, true) => "explore only looks, general also changes files and runs commands",
        (true, false) => "explore only looks",
        (false, true) => "general changes files and runs commands",
        (false, false) => "the agent to send",
    };
    let task = match only_plans {
        true => "All it needs to know: what to find, where, what to report",
        false => "All it needs to know: what to find or do, where, what to report",
    };
    let mut properties = json!({
        "kind": { "type": "string", "enum": kinds, "description": what },
        "title": { "type": "string", "description": "3 to 6 words for the user" },
        "task": {
            "type": "string",
            "description": task,
        },
    });
    if let OtherModels::These(models) = models {
        let about = format!(
            "Only when the user asks for a model or a provider for this agent: a name from here, or just the provider. Else leave it out. {models}"
        );
        properties["model"] = json!({ "type": "string", "description": about });
    }
    let about = match only_plans {
        true => ONLY_LOOKS,
        false => WORKS_NOW,
    };
    let team = if in_a_team && !only_plans {
        IN_A_TEAM
    } else {
        ""
    };
    let locked = match models {
        OtherModels::Locked => LOCKED,
        OtherModels::None | OtherModels::These(_) => "",
    };
    ToolSpec {
        name: NAME.into(),
        description: format!("{about}{team}{locked}").into(),
        parameters: json!({
            "type": "object",
            "properties": properties,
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
            model: asked.model.filter(|model| !model.trim().is_empty()),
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
    fn a_model_is_offered_only_when_there_is_a_choice() {
        let kinds = ["explore".to_owned()];
        let offered = |models| {
            let spec = spec(&kinds, &models, false, false);
            let model = &spec.parameters["properties"]["model"]["description"];
            let model = model.as_str().map(str::to_owned);
            (model, spec.description.contains("Settings > Agents"))
        };
        assert_eq!(offered(OtherModels::None), (None, false));
        assert_eq!(offered(OtherModels::Locked), (None, true));
        let (about, is_locked) = offered(OtherModels::These("groq: a, b".into()));
        assert!(about.unwrap().ends_with("groq: a, b") && !is_locked);
        let asked = |model: serde_json::Value| {
            let input = json!({ "kind": "explore", "title": "", "task": "Look", "model": model });
            read(&input).unwrap().model
        };
        assert_eq!(asked(json!("groq")).as_deref(), Some("groq"));
        assert_eq!((asked(json!(" ")), asked(json!(null))), (None, None));
    }

    #[test]
    fn how_a_team_works_is_told_only_to_who_has_one() {
        let about = |only_plans, in_a_team| {
            let spec = spec(&[], &OtherModels::None, only_plans, in_a_team);
            spec.description.contains("tell_agent")
        };
        assert!(about(false, true) && !about(false, false) && !about(true, true));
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
