use serde::Deserialize;
use serde_json::json;

use crate::provider::{Call, ToolSpec};
use crate::tools::action::input;

pub const NAME: &str = "make_picture";

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct MakePicture {
    pub prompt: String,
    #[serde(default)]
    pub change_last: bool,
}

pub fn spec() -> ToolSpec {
    ToolSpec {
        name: NAME.into(),
        description: "Make a picture for the user, who sees it in the conversation. Only when they want a picture.".into(),
        parameters: json!({
            "type": "object",
            "properties": {
                "prompt": {
                    "type": "string",
                    "description": "What to show, in detail, or what to change",
                },
                "change_last": {
                    "type": "boolean",
                    "description": "True to start from the last picture of the conversation",
                },
            },
            "required": ["prompt"],
        }),
    }
}

impl MakePicture {
    pub fn read(call: &Call) -> Result<Self, String> {
        let wish: Self = input(call)?;
        if wish.prompt.trim().is_empty() {
            return Err("The prompt is empty. Say what the picture shows.".into());
        }
        Ok(wish)
    }
}
