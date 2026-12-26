use common::ProcessId;
use serde::Deserialize;
use serde_json::json;

use crate::provider::ToolSpec;

pub const NAME: &str = "check_command";

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct CheckCommand {
    process: u64,
    #[serde(default)]
    pub all: bool,
    #[serde(default)]
    pub stop: bool,
}

pub fn spec() -> ToolSpec {
    ToolSpec {
        name: NAME.into(),
        description: "See what is new from a command in the background, or stop it. Not for waiting: you are woken."
            .into(),
        parameters: json!({
            "type": "object",
            "properties": {
                "process": { "type": "integer" },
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
}
