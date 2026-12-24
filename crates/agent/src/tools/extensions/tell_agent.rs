use serde::Deserialize;
use serde_json::json;

use crate::provider::ToolSpec;

pub const NAME: &str = "tell_agent";

const FOR_MAIN: &str = "Write to an agent that you sent. At work, it reads this before its next step. Done, it goes on with all it already knows: better than a new agent for more of the same. They also write to each other, as when one checks what another makes.";

const FOR_HELPERS: &str = "Write to an agent of your team or to main, only what changes its work: a mistake in its part, something you changed that it uses, what it should check. It reads this before its next step, or goes on with it if it was done. Don't wait for an answer: go on, or end with your report, and you go on when it writes to you.";

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct TellAgent {
    pub to: String,
    pub text: String,
}

pub fn spec(for_main: bool) -> ToolSpec {
    let about = if for_main { FOR_MAIN } else { FOR_HELPERS };
    ToolSpec {
        name: NAME.into(),
        description: about.into(),
        parameters: json!({
            "type": "object",
            "properties": {
                "to": { "type": "string", "description": "Its title, or all for everyone at work" },
                "text": { "type": "string", "description": "Short, with the file and the line" },
            },
            "required": ["to", "text"],
        }),
    }
}
