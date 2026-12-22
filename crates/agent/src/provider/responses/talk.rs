use serde_json::{Value, json};

use crate::provider::{Call, ChatMessage, Question, ToolSpec};

pub(super) fn request(question: &Question<'_>) -> Value {
    let mut input = Vec::new();
    for message in question.messages {
        add(message, question.model, &mut input);
    }
    let mut request = json!({
        "model": question.model,
        "input": input,
        "store": false,
        "stream": true,
    });
    let system = question
        .messages
        .iter()
        .filter_map(|message| match message {
            ChatMessage::System { content } => Some(content.trim()),
            _ => None,
        });
    let system = system.collect::<Vec<_>>().join("\n\n");
    if !system.is_empty() {
        request["instructions"] = system.into();
    }
    if let Some(on) = question.thinking {
        let effort = if on { "medium" } else { "none" };
        request["reasoning"] = json!({ "effort": effort });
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

fn add(message: &ChatMessage, model: &str, input: &mut Vec<Value>) {
    match message {
        ChatMessage::System { .. } => {}
        ChatMessage::User { content } | ChatMessage::Summary { content } => {
            input.push(json!({ "role": "user", "content": content }));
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
        ChatMessage::Tool { call, content, .. } => {
            input.push(json!({
                "type": "function_call_output",
                "call_id": call,
                "output": content,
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
            },
        ];
        let request = request(&Question {
            model,
            messages: &talk,
            tools: &[],
            longest_answer: None,
            thinking: None,
        });
        assert_eq!(request["instructions"], "Be brief.");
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
        assert_eq!(input("gpt-6.3-astra", None), expected);
    }

    #[test]
    fn thoughts_go_back_only_to_the_model_that_had_them() {
        let thought = json!({ "type": "reasoning", "id": "rs_1", "encrypted_content": "x" });
        let original = Some(Original {
            model: "gpt-6.3-astra".into(),
            follows: 0,
            blocks: vec![thought.clone()],
        });
        assert_eq!(input("gpt-6.3-astra", original.clone())[1], thought);
        assert_eq!(input("gpt-5.5", original)[1]["role"], "assistant");
    }
}
