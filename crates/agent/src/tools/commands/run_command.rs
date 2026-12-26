use std::time::Duration;

use serde::{Deserialize, Deserializer, de};
use serde_json::{Value, json};

use crate::project::commands::{Nature, WAY_OUT, about_shell};
use crate::provider::ToolSpec;

pub const NAME: &str = "run_command";

const USUAL_FIRST_LOOK: u64 = 8;
const LONGEST_FIRST_LOOK: u64 = 60;
const MOST_SECONDS: u64 = 24 * 60 * 60;

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct RunCommand {
    pub command: String,
    #[serde(alias = "path", alias = "cwd", alias = "directory", alias = "workdir")]
    pub folder: Option<String>,
    #[serde(default, deserialize_with = "nature")]
    pub background: Option<Nature>,
    pub seconds: Option<u64>,
    #[serde(default)]
    pub outside: bool,
}

fn nature<'de, D: Deserializer<'de>>(from: D) -> Result<Option<Nature>, D::Error> {
    match Value::deserialize(from)? {
        Value::Null | Value::Bool(false) => Ok(None),
        Value::Bool(true) => Ok(Some(Nature::Server)),
        Value::String(word) => match word.to_lowercase().as_str() {
            "work" => Ok(Some(Nature::Work)),
            "server" | "true" => Ok(Some(Nature::Server)),
            "" | "false" | "none" => Ok(None),
            _ => Err(de::Error::custom("background is work or server")),
        },
        _ => Err(de::Error::custom("background is work or server")),
    }
}

pub fn spec(locked: bool) -> ToolSpec {
    let mut properties = json!({
        "command": { "type": "string" },
        "folder": { "type": "string", "description": "If not the project folder" },
        "background": {
            "type": "string",
            "enum": ["work", "server"],
            "description": "Don't wait. work ends by itself, like a long build, and wakes you; server stays on, also an app with a window",
        },
        "seconds": { "type": "integer", "minimum": 1, "description": "Stop it after this long. If missing, after 120 it goes on as work" },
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

    pub fn limit(&self) -> Option<Duration> {
        let seconds = self.seconds?.clamp(1, MOST_SECONDS);
        Some(Duration::from_secs(seconds))
    }

    pub fn first_look(&self) -> Duration {
        let seconds = self.seconds.unwrap_or(USUAL_FIRST_LOOK);
        Duration::from_secs(seconds.clamp(1, LONGEST_FIRST_LOOK))
    }
}

pub fn in_one_line(command: &str) -> String {
    command.split_whitespace().collect::<Vec<_>>().join(" ")
}
