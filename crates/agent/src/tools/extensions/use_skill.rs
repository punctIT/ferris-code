use serde::Deserialize;
use serde_json::json;

use crate::provider::ToolSpec;

pub const NAME: &str = "use_skill";

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct UseSkill {
    pub name: String,
    #[serde(default)]
    pub arguments: String,
}

pub fn spec() -> ToolSpec {
    ToolSpec {
        name: NAME.into(),
        description: "Get the instructions of a skill, then follow them.".into(),
        parameters: json!({
            "type": "object",
            "properties": {
                "name": { "type": "string" },
                "arguments": { "type": "string", "description": "What to use it on" },
            },
            "required": ["name"],
        }),
    }
}
