use serde_json::{Value, json};

use crate::pictures::Seen;
use crate::provider::apis::responses::reuse::ask_for;
use crate::provider::apis::responses::{Manner, Thoughts};
use crate::provider::message::conversation_mark::mark_of;
use crate::provider::message::shown_pictures::Viewer;
use crate::provider::{Call, ChatMessage, Question, Thought, ToolSpec};

const MOST_PICTURES: usize = 50;

pub(super) fn request(question: &Question<'_>, manner: Manner) -> Value {
    let mut input = Vec::new();
    let mut viewer = Viewer::new(question, MOST_PICTURES);
    for message in question.messages {
        let shown = viewer.show(message);
        let content = content(shown.text, &shown.pictures);
        add(message, content, question.model, &mut input);
    }
    let mut request = json!({
        "model": question.model,
        "input": input,
        "store": false,
        "stream": true,
    });
    let mark = mark_of(question.messages);
    ask_for(manner.reuse, question.model, mark, &mut request);
    let thinks = manner.thoughts != Thoughts::NotAsked;
    if let Some(thought) = question.thought.filter(|_| thinks) {
        request["reasoning"] = json!({ "effort": thought.effort() });
        if manner.thoughts == Thoughts::Told && thought != Thought::Off {
            request["reasoning"]["summary"] = "auto".into();
        }
    }
    if !question.tools.is_empty() {
        request["tools"] = question.tools.iter().map(tool).collect();
    }
    request
}

fn tool(tool: &ToolSpec) -> Value {
    json!({
        "type": "function",
        "name": tool.name,
        "description": tool.description,
        "parameters": tool.parameters,
        "strict": false,
    })
}

fn content(text: String, pictures: &[Seen]) -> Value {
    if pictures.is_empty() {
        return text.into();
    }
    let mut parts = vec![json!({ "type": "input_text", "text": text })];
    parts.extend(pictures.iter().map(|seen| {
        let address = seen.as_address();
        json!({ "type": "input_image", "image_url": address })
    }));
    parts.into()
}

fn add(message: &ChatMessage, shown: Value, model: &str, input: &mut Vec<Value>) {
    match message {
        ChatMessage::System { .. } => {
            input.push(json!({ "role": "developer", "content": shown }));
        }
        ChatMessage::User { .. } | ChatMessage::Summary { .. } | ChatMessage::Report { .. } => {
            input.push(json!({ "role": "user", "content": shown }));
        }
        ChatMessage::Assistant {
            content,
            calls,
            original,
        } => match original.as_ref().filter(|original| original.model == model) {
            Some(original) => input.extend(original.blocks.iter().cloned()),
            None => {
                if !content.trim().is_empty() {
                    input.push(json!({ "role": "assistant", "content": content }));
                }
                input.extend(calls.iter().map(call));
            }
        },
        ChatMessage::Tool { call, .. } => {
            input.push(json!({
                "type": "function_call_output",
                "call_id": call,
                "output": shown,
            }));
        }
    }
}

fn call(call: &Call) -> Value {
    json!({
        "type": "function_call",
        "call_id": call.id,
        "name": call.name,
        "arguments": call.valid_input().to_string(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::provider::Original;
    use crate::provider::apis::responses::reuse::MARK;

    fn input(model: &str, original: Option<Original>) -> Value {
        let talk = [
            ChatMessage::system("Be brief."),
            ChatMessage::user("Look"),
            ChatMessage::Assistant {
                content: "I'll read it.".into(),
                calls: vec![Call {
                    id: "a".into(),
                    name: "read_file".into(),
                    arguments: r#"{"path":"a.rs"}"#.into(),
                }],
                original,
            },
            ChatMessage::Tool {
                call: "a".into(),
                content: "fn main() {}".into(),
                failed: false,
                pictures: Vec::new(),
            },
        ];
        let request = request(&Question::plain(model, &talk), Manner::default());
        assert!(request.get("instructions").is_none());
        assert_eq!(request[MARK], mark_of(&talk));
        assert_eq!(request["store"], false);
        assert!(request.get("tools").is_none());
        request["input"].clone()
    }

    #[test]
    fn a_talk_becomes_a_list_of_items() {
        let expected = json!([
            { "role": "user", "content": "Look" },
            { "role": "assistant", "content": "I'll read it." },
            {
                "type": "function_call", "call_id": "a", "name": "read_file",
                "arguments": "{\"path\":\"a.rs\"}",
            },
            { "type": "function_call_output", "call_id": "a", "output": "fn main() {}" },
        ]);
        let input = input("gpt-6.3-astra", None);
        assert_eq!(input[0]["content"][0]["text"], "Be brief.");
        assert_eq!(
            input.as_array().unwrap()[1..],
            *expected.as_array().unwrap()
        );
    }

    #[test]
    fn thoughts_go_back_only_to_the_model_that_had_them() {
        let thought = json!({ "type": "reasoning", "id": "rs_1", "encrypted_content": "x" });
        let original = Some(Original {
            model: "gpt-6.3-astra".into(),
            follows: 0,
            blocks: vec![thought.clone()],
        });
        assert_eq!(input("gpt-6.3-astra", original.clone())[2], thought);
        assert_eq!(input("gpt-5.5", original)[2]["role"], "assistant");
    }
}
