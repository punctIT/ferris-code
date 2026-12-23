use serde::Deserialize;
use serde_json::json;

use crate::provider::ToolSpec;

pub const NAME: &str = "show_page";

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct ShowPage {
    #[serde(alias = "url", alias = "path")]
    pub address: String,
    pub look: Option<bool>,
}

pub fn spec() -> ToolSpec {
    ToolSpec {
        name: NAME.into(),
        description: "Open any site, also a local one, a video, or a file, such as a PDF, in the panel for the user.".into(),
        parameters: json!({
            "type": "object",
            "properties": {
                "address": { "type": "string", "description": "Or a path" },
                "look": { "type": "boolean", "description": "Also see it, as see_page does" },
            },
            "required": ["address"],
        }),
    }
}
