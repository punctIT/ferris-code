use std::time::Duration;

use serde_json::{Value, json};

#[derive(Debug, Clone)]
pub struct Reply {
    pub(super) status: u16,
    pub(super) headers: Vec<String>,
    pub(super) pieces: Vec<String>,
    pub(super) pause: Duration,
}

fn data(value: &Value) -> String {
    format!("data: {value}\n\n")
}

fn event(value: &Value) -> String {
    let name = value["type"].as_str().unwrap_or_default();
    format!("event: {name}\ndata: {value}\n\n")
}

impl Reply {
    fn stream(pieces: Vec<String>) -> Self {
        Self {
            status: 200,
            headers: vec!["content-type: text/event-stream".into()],
            pieces,
            pause: Duration::ZERO,
        }
    }

    fn ended(mut self, reason: &str) -> Self {
        let end = json!({ "choices": [{ "index": 0, "delta": {}, "finish_reason": reason }] });
        let usage = json!({ "prompt_tokens": 40, "completion_tokens": 10 });
        self.pieces.push(data(&end));
        self.pieces
            .push(data(&json!({ "choices": [], "usage": usage })));
        self.pieces.push("data: [DONE]\n\n".into());
        self
    }

    pub fn answer(words: &[&str]) -> Self {
        Self::broken(words).ended("stop")
    }

    pub fn broken(words: &[&str]) -> Self {
        let piece = |word: &&str| {
            let delta = json!({ "content": word });
            data(&json!({ "choices": [{ "index": 0, "delta": delta }] }))
        };
        Self::stream(words.iter().map(piece).collect())
    }

    pub fn deltas(deltas: &[Value], reason: &str) -> Self {
        let piece = |delta| data(&json!({ "choices": [{ "index": 0, "delta": delta }] }));
        Self::stream(deltas.iter().map(piece).collect()).ended(reason)
    }

    pub fn broken_by(error: &Value) -> Self {
        let choice = json!({ "index": 0, "delta": {}, "finish_reason": "error" });
        let piece = json!({ "error": error, "choices": [choice] });
        Self::stream(vec![data(&piece)])
    }

    pub fn calls(words: &[&str], calls: &[(&str, Value)]) -> Self {
        let mut reply = Self::broken(words);
        for (i, (name, input)) in calls.iter().enumerate() {
            let function = json!({ "name": name, "arguments": input.to_string() });
            let id = format!("{name}-{i}");
            let call = json!({ "index": i, "id": id, "type": "function", "function": function });
            let delta = json!({ "tool_calls": [call] });
            let piece = json!({ "choices": [{ "index": 0, "delta": delta }] });
            reply.pieces.push(data(&piece));
        }
        reply.ended("tool_calls")
    }

    pub fn signed_call(name: &str, input: &Value, extra: &Value) -> Self {
        let function = json!({ "name": name, "arguments": input.to_string() });
        let call = json!({
            "index": 0, "id": "", "type": "function",
            "function": function, "extra_content": extra,
        });
        let delta = json!({ "tool_calls": [call] });
        let piece = json!({ "choices": [{ "index": 0, "delta": delta }] });
        Self::stream(vec![data(&piece)]).ended("stop")
    }

    pub fn responses(items: &[Value]) -> Self {
        let mut pieces = Vec::new();
        for item in items {
            pieces.push(event(
                &json!({ "type": "response.output_item.added", "item": item }),
            ));
            for part in item["summary"].as_array().into_iter().flatten() {
                let text = &part["text"];
                pieces.push(event(
                    &json!({ "type": "response.reasoning_summary_part.added" }),
                ));
                pieces.push(event(
                    &json!({ "type": "response.reasoning_summary_text.delta", "delta": text }),
                ));
            }
            for part in item["content"].as_array().into_iter().flatten() {
                let text = &part["text"];
                pieces.push(event(
                    &json!({ "type": "response.output_text.delta", "delta": text }),
                ));
            }
            pieces.push(event(
                &json!({ "type": "response.output_item.done", "item": item }),
            ));
        }
        let usage = json!({ "input_tokens": 40, "output_tokens": 10 });
        let response = json!({ "status": "completed", "error": null, "usage": usage });
        let end = json!({ "type": "response.completed", "response": response });
        pieces.push(event(&end));
        Self::stream(pieces)
    }

    pub fn claude(blocks: &[Value], stop_reason: &str) -> Self {
        let usage =
            json!({ "input_tokens": 40, "cache_read_input_tokens": 100, "output_tokens": 1 });
        let message = json!({
            "id": "msg_1", "type": "message", "role": "assistant", "model": "claude-fake",
            "content": [], "stop_reason": null, "stop_sequence": null, "usage": usage,
        });
        let mut pieces = vec![event(
            &json!({ "type": "message_start", "message": message }),
        )];
        for (index, block) in blocks.iter().enumerate() {
            let mut start = block.clone();
            let deltas = match block["type"].as_str() {
                Some("text") => {
                    start["text"] = "".into();
                    vec![json!({ "type": "text_delta", "text": block["text"] })]
                }
                Some("tool_use") => {
                    start["input"] = json!({});
                    let input = block["input"].to_string();
                    let half = input.floor_char_boundary(input.len() / 2);
                    [&input[..half], &input[half..]]
                        .map(|part| json!({ "type": "input_json_delta", "partial_json": part }))
                        .to_vec()
                }
                Some("thinking") => {
                    start["signature"] = "".into();
                    start["thinking"] = "".into();
                    vec![
                        json!({ "type": "thinking_delta", "thinking": block["thinking"] }),
                        json!({ "type": "signature_delta", "signature": block["signature"] }),
                    ]
                }
                _ => Vec::new(),
            };
            let start =
                json!({ "type": "content_block_start", "index": index, "content_block": start });
            pieces.push(event(&start));
            pieces.extend(deltas.iter().map(|delta| {
                event(&json!({ "type": "content_block_delta", "index": index, "delta": delta }))
            }));
            pieces.push(event(
                &json!({ "type": "content_block_stop", "index": index }),
            ));
        }
        let delta = json!({ "stop_reason": stop_reason, "stop_sequence": null });
        let usage = json!({ "output_tokens": 10 });
        let delta = json!({ "type": "message_delta", "delta": delta, "usage": usage });
        pieces.push(event(&delta));
        pieces.push(event(&json!({ "type": "message_stop" })));
        Self::stream(pieces)
    }

    pub fn status(status: u16, body: &str) -> Self {
        Self {
            status,
            headers: Vec::new(),
            pieces: vec![body.into()],
            pause: Duration::ZERO,
        }
    }

    pub fn page(kind: &str, body: &str) -> Self {
        Self::status(200, body).header(&format!("content-type: {kind}"))
    }

    pub fn moved(place: &str) -> Self {
        Self::status(302, "").header(&format!("location: {place}"))
    }

    pub fn header(mut self, header: &str) -> Self {
        self.headers.push(header.into());
        self
    }

    pub fn slowly(mut self, pause: Duration) -> Self {
        self.pause = pause;
        self
    }
}
