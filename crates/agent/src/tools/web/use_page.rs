use common::{PageDeed, PageScroll};
use serde::Deserialize;
use serde_json::json;

use crate::provider::ToolSpec;

pub const NAME: &str = "use_page";

const NOTHING_TO_DO: &str = "Give the number of an item in on, or a direction in scroll.";

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct UsePage {
    on: Option<u32>,
    text: Option<String>,
    enter: Option<bool>,
    scroll: Option<PageScroll>,
}

pub fn spec() -> ToolSpec {
    ToolSpec {
        name: NAME.into(),
        description: "Press or fill in an item of the page in the panel by its number, or scroll. Gives the page after that.".into(),
        parameters: json!({
            "type": "object",
            "properties": {
                "on": { "type": "integer", "description": "12 for [12]" },
                "text": { "type": "string", "description": "Goes in the field, instead of what it holds" },
                "enter": { "type": "boolean", "description": "Press Enter after it" },
                "scroll": { "type": "string", "enum": ["up", "down"] },
            },
        }),
    }
}

impl UsePage {
    pub fn deed(self) -> Result<PageDeed, String> {
        let enter = self.enter.unwrap_or_default();
        match (self.on, self.scroll) {
            (Some(on), _) if self.text.is_some() || enter => Ok(PageDeed::Type {
                on,
                text: self.text,
                enter,
            }),
            (Some(on), _) => Ok(PageDeed::Press(on)),
            (None, Some(scroll)) => Ok(PageDeed::Scroll(scroll)),
            (None, None) => Err(NOTHING_TO_DO.into()),
        }
    }
}
