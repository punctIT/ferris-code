use std::time::Duration;

use serde::Deserialize;
use serde_json::json;

use crate::provider::ToolSpec;

pub const NAME: &str = "run_command";

#[cfg(windows)]
const ABOUT: &str = "Run a command in the project folder with Windows PowerShell 5.1; separate commands with ; because && doesn't exist there. Nobody can type into it. Use background for what doesn't end by itself, like a server.";

#[cfg(not(windows))]
const ABOUT: &str = "Run a command in the project folder with sh. Nobody can type into it. Use background for what doesn't end by itself, like a server.";

const USUAL_SECONDS: u64 = 120;
const MOST_SECONDS: u64 = 1200;

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct RunCommand {
    pub command: String,
    #[serde(default)]
    pub background: bool,
    pub seconds: Option<u64>,
    #[serde(default)]
    pub outside: bool,
}

pub fn spec(locked: bool) -> ToolSpec {
    let mut properties = json!({
        "command": { "type": "string" },
        "background": { "type": "boolean", "description": "Leave it running and go on" },
        "seconds": { "type": "integer", "minimum": 1, "description": "Stop it after this long; 120 if missing" },
    });
    if locked {
        properties["outside"] = json!({
            "type": "boolean",
            "description": "Needed to change files outside the project or in .git, like installing or git commit",
        });
    }
    ToolSpec {
        name: NAME.into(),
        description: ABOUT.into(),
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

    pub fn in_one_line(&self) -> String {
        in_one_line(&self.command)
    }
}

pub fn in_one_line(command: &str) -> String {
    command.split_whitespace().collect::<Vec<_>>().join(" ")
}
