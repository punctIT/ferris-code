use serde::Deserialize;
use serde_json::json;

use crate::mcp::Offer;
use crate::provider::ToolSpec;

pub const NAME: &str = "find_mcp_tools";

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct FindMcpTools {
    pub words: String,
}

pub fn spec(offer: &Offer) -> ToolSpec {
    let servers = offer.servers();
    ToolSpec {
        name: NAME.into(),
        description: format!("Find a tool of the connected MCP servers: {servers}. Gives the name, what it does and its input. Then use it with use_mcp_tool.").into(),
        parameters: json!({
            "type": "object",
            "properties": {
                "words": { "type": "string", "description": "What you want to do, in a few English words" },
            },
            "required": ["words"],
        }),
    }
}
