use std::time::Duration;

use serde::Deserialize;
use serde_json::json;

use crate::project::commands::{WAY_OUT, about_shell};
use crate::provider::ToolSpec;

pub const NAME: &str = "run_command";

const USUAL_SECONDS: u64 = 120;
const USUAL_FIRST_LOOK: u64 = 8;
const LONGEST_FIRST_LOOK: u64 = 60;
const MOST_SECONDS: u64 = 1200;

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct RunCommand {
    pub command: String,
    #[serde(alias = "path", alias = "cwd", alias = "directory", alias = "workdir")]
    pub folder: Option<String>,
    #[serde(default)]
    pub background: bool,
    pub seconds: Option<u64>,
    #[serde(default)]
    pub outside: bool,
}

pub fn spec(locked: bool) -> ToolSpec {
    let mut properties = json!({
        "command": { "type": "string" },
        "folder": { "type": "string", "description": "If not the project folder" },
        "background": { "type": "boolean", "description": "For what doesn't end by itself, like a server" },
        "seconds": { "type": "integer", "minimum": 1, "description": "Stop it after this long; 120 if missing. In the background only watch its start" },
    });
    if locked {
        properties["outside"] = json!({
            "type": "boolean",
            "description": WAY_OUT,
        });
    }
    ToolSpec {
        name: NAME.into(),
        description: format!("Run a command {}. Nobody can type into it.", about_shell()).into(),
        parameters: json!({
            "type": "object",
            "properties": properties,
            "required": ["command"],
        }),
    }
}

impl RunCommand {
    pub fn checked(self) -> Result<Self, String> {
        let command = self.command.trim().to_owned();
        if command.is_empty() || command.contains('\0') {
            return Err("There is no command to run.".into());
        }
        Ok(Self { command, ..self })
    }

    pub fn longest(&self) -> Duration {
        let seconds = self.seconds.unwrap_or(USUAL_SECONDS);
        Duration::from_secs(seconds.clamp(1, MOST_SECONDS))
    }

    pub fn first_look(&self) -> Duration {
        let seconds = self.seconds.unwrap_or(USUAL_FIRST_LOOK);
        Duration::from_secs(seconds.clamp(1, LONGEST_FIRST_LOOK))
    }
}

pub fn in_one_line(command: &str) -> String {
    command.split_whitespace().collect::<Vec<_>>().join(" ")
}
