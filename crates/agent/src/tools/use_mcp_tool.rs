use serde::Deserialize;
use serde_json::{Value, json};

use crate::provider::ToolSpec;

pub const NAME: &str = "use_mcp_tool";

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct UseMcpTool {
    pub name: String,
    #[serde(default)]
    pub input: Value,
}

pub fn spec() -> ToolSpec {
    ToolSpec {
        name: NAME.into(),
        description: "Use a tool found with find_mcp_tools.".into(),
        parameters: json!({
            "type": "object",
            "properties": {
                "name": { "type": "string", "description": "The whole name, such as mcp__server__tool" },
                "input": { "type": "object", "description": "The input that tool asks for" },
            },
            "required": ["name", "input"],
        }),
    }
}
