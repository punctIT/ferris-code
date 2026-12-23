use common::Question;
use serde::Deserialize;
use serde_json::json;

use crate::provider::ToolSpec;
use crate::tools::clip;

pub const NAME: &str = "ask_user";

const MOST_OPTIONS: usize = 6;
const LONGEST_QUESTION: usize = 1000;
const LONGEST_OPTION: usize = 160;

#[derive(Deserialize)]
pub struct Input {
    question: String,
    options: Option<Vec<String>>,
}

pub fn spec() -> ToolSpec {
    ToolSpec {
        name: NAME.into(),
        description:
            "Ask the user something only they can decide. The user can always write another answer."
                .into(),
        parameters: json!({
            "type": "object",
            "properties": {
                "question": { "type": "string" },
                "options": {
                    "type": "array",
                    "items": { "type": "string" },
                    "description": "Up to 4 short answers to choose from",
                },
            },
            "required": ["question"],
        }),
    }
}

pub fn read(input: Input) -> Result<Question, String> {
    let text = clip(input.question.trim(), LONGEST_QUESTION);
    if text.is_empty() {
        return Err("The question is empty.".into());
    }
    let mut options: Vec<String> = Vec::new();
    for option in input.options.into_iter().flatten() {
        let option = clip(option.trim(), LONGEST_OPTION);
        if !option.is_empty() && !options.contains(&option) && options.len() < MOST_OPTIONS {
            options.push(option);
        }
    }
    Ok(Question { text, options })
}
