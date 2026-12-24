use serde::Deserialize;
use serde_json::json;

use crate::provider::ToolSpec;

pub const NAME: &str = "tell_agent";

const FOR_MAIN: &str = "Write to an agent that you sent. At work, it reads this before its next step. Done, it goes on with all it already knows: better than a new agent for more of the same. They also write to each other this way, as when one checks what another makes. If one asks you something, answer it here.";

const FOR_HELPERS: &str = "Write to an agent of your team or to main. This is the only way to talk to them: they don't see your answers, and a file or a script is no message. Write what they need: a mistake in their part, a change they use, a question, an answer. They read it before their next step, also when they start later or were done. Answers come to you by themselves: don't look for them with tools. Go on, or end with what you have, and you go on when they write.";

const TO_FOR_MAIN: &str = "Its title, or all for everyone at work";
const TO_FOR_HELPERS: &str = "Its title, main, user, or all for everyone at work";

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct TellAgent {
    pub to: String,
    pub text: String,
    #[serde(default)]
    pub needs_answer: bool,
}

pub fn spec(for_main: bool) -> ToolSpec {
    let about = if for_main { FOR_MAIN } else { FOR_HELPERS };
    let to = if for_main {
        TO_FOR_MAIN
    } else {
        TO_FOR_HELPERS
    };
    let mut properties = json!({
        "to": { "type": "string", "description": to },
        "text": { "type": "string", "description": "Short, with the file and the line" },
    });
    if !for_main {
        properties["needs_answer"] =
            json!({ "type": "boolean", "description": "true for a question" });
    }
    ToolSpec {
        name: NAME.into(),
        description: about.into(),
        parameters: json!({
            "type": "object",
            "properties": properties,
            "required": ["to", "text"],
        }),
    }
}
