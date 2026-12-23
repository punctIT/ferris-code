use serde::Deserialize;
use serde_json::json;

use crate::provider::ToolSpec;

pub const NAME: &str = "show_page";

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct ShowPage {
    #[serde(alias = "url")]
    pub address: String,
}

pub fn spec() -> ToolSpec {
    ToolSpec {
        name: NAME.into(),
        description: "Open a site for the user, also one on this computer. You don't see it: read_web_page gives its text.".into(),
        parameters: json!({
            "type": "object",
            "properties": {
                "address": { "type": "string" },
            },
            "required": ["address"],
        }),
    }
}
