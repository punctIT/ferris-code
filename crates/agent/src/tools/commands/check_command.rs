use std::time::Duration;

use common::ProcessId;
use serde::Deserialize;
use serde_json::json;

use crate::provider::ToolSpec;

pub const NAME: &str = "check_command";

const MOST_SECONDS: u64 = 120;

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct CheckCommand {
    process: u64,
    wait: Option<u64>,
    #[serde(default)]
    pub all: bool,
    #[serde(default)]
    pub stop: bool,
}

pub fn spec() -> ToolSpec {
    ToolSpec {
        name: NAME.into(),
        description: "See what a command in the background wrote since your last look, or stop it."
            .into(),
        parameters: json!({
            "type": "object",
            "properties": {
                "process": { "type": "integer" },
                "wait": { "type": "integer", "description": "Seconds to wait for its end" },
                "all": { "type": "boolean" },
                "stop": { "type": "boolean" },
            },
            "required": ["process"],
        }),
    }
}

impl CheckCommand {
    pub fn process(&self) -> ProcessId {
        ProcessId(self.process)
    }

    pub fn wait(&self) -> Duration {
        Duration::from_secs(self.wait.unwrap_or(0).min(MOST_SECONDS))
    }
}
