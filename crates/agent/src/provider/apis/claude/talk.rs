use std::hash::{DefaultHasher, Hash, Hasher};

use anthropic::types::beta::messages::{
    BetaContentBlock, BetaContentBlockParam, BetaMessage, BetaMessageParam, BetaToolUnion,
};
use serde_json::{Value, json};

use crate::pictures::Seen;
use crate::provider::message::shown_pictures::Viewer;
use crate::provider::{Call, ChatMessage, Failure, Original, Question, ToolSpec};

const MOST_PICTURES: usize = 90;

pub(super) struct Talk {
    pub system: String,
    tools: Value,
    messages: Value,
    follows: u64,
}

impl Talk {
    pub(super) fn new(question: &Question<'_>) -> Self {
        let system = system(question.messages);
        let tools: Value = question.tools.iter().map(tool).collect();
        let mut hasher = DefaultHasher::new();
        system.hash(&mut hasher);
        tools.to_string().hash(&mut hasher);
        let mut stale = 0;
        for (i, message) in question.messages.iter().enumerate() {
            let known = original(message);
            if known.is_some_and(|o| o.model != question.model || o.follows != hasher.finish()) {
                stale = i + 1;
            }
            remember(message, &mut hasher);
        }
        let mut list = Vec::new();
        let mut viewer = Viewer::new(question, MOST_PICTURES);
        for (i, message) in question.messages.iter().enumerate() {
            let shown = viewer.show(message);
            let content = content(shown.text, &shown.pictures);
            add(message, content, i < stale, &mut list);
        }
        Self {
            system,
            tools,
            messages: Value::Array(list),
            follows: hasher.finish(),
        }
    }

    pub(super) fn messages(&self) -> Result<Vec<BetaMessageParam>, Failure> {
        serde_json::from_value(self.messages.clone()).map_err(|_| unreadable())
    }

    pub(super) fn tools(&self) -> Result<Vec<BetaToolUnion>, Failure> {
        serde_json::from_value(self.tools.clone()).map_err(|_| unreadable())
    }

    pub(super) fn original(&self, model: &str, message: BetaMessage) -> Option<Original> {
        let blocks = message.content;
        let switched = |block: &BetaContentBlock| matches!(block, BetaContentBlock::Fallback(_));
        let end = blocks.iter().rposition(switched).unwrap_or(0);
        let thinks = |block: &BetaContentBlock| {
            matches!(
                block,
                BetaContentBlock::Thinking(_) | BetaContentBlock::RedactedThinking(_)
            )
        };
        if !blocks.iter().any(|block| thinks(block) || switched(block)) {
            return None;
        }
        let kept = blocks.into_iter().enumerate().filter(|(i, block)| {
            let lost = thinks(block) || matches!(block, BetaContentBlock::ToolUse(_));
            let empty = matches!(block, BetaContentBlock::Text(text) if text.text.is_empty());
            !empty && !(lost && *i < end)
        });
        let blocks = kept
            .map(|(_, block)| serde_json::to_value(BetaContentBlockParam::from(block)).ok())
            .collect::<Option<Vec<Value>>>()?;
        Some(Original {
            model: model.to_owned(),
            follows: self.follows,
            blocks,
        })
    }
}

fn unreadable() -> Failure {
    Failure::Refused("This conversation can't be sent.".into())
}

fn system(messages: &[ChatMessage]) -> String {
    let parts = messages.iter().filter_map(|message| match message {
        ChatMessage::System { content } => Some(content.trim()),
        _ => None,
    });
    parts.collect::<Vec<_>>().join("\n\n")
}

fn tool(tool: &ToolSpec) -> Value {
    json!({
        "name": tool.name,
        "description": tool.description,
        "input_schema": tool.parameters,
        "eager_input_streaming": true,
    })
}

fn original(message: &ChatMessage) -> Option<&Original> {
    match message {
        ChatMessage::Assistant { original, .. } => original.as_ref(),
        _ => None,
    }
}

fn remember(message: &ChatMessage, hasher: &mut DefaultHasher) {
    let kind = match message {
        ChatMessage::System { .. } => return,
        ChatMessage::User { .. } | ChatMessage::Summary { .. } | ChatMessage::Report { .. } => 1u8,
        ChatMessage::Assistant { .. } => 2,
        ChatMessage::Tool { .. } => 3,
    };
    kind.hash(hasher);
    message.content().hash(hasher);
    for picture in message.pictures() {
        picture.file.hash(hasher);
    }
    for call in message.calls() {
        (&call.id, &call.name, &call.arguments).hash(hasher);
    }
    if let ChatMessage::Tool { call, failed, .. } = message {
        (call, failed).hash(hasher);
    }
}

fn content(text: String, pictures: &[Seen]) -> Value {
    if pictures.is_empty() {
        return text.into();
    }
    let mut parts = vec![json!({ "type": "text", "text": text })];
    parts.extend(pictures.iter().map(|seen| {
        let source = json!({ "type": "base64", "media_type": seen.kind, "data": seen.data });
        json!({ "type": "image", "source": source })
    }));
    parts.into()
}

fn add(message: &ChatMessage, shown: Value, stale: bool, list: &mut Vec<Value>) {
    match message {
        ChatMessage::System { .. } => {}
        ChatMessage::User { .. } | ChatMessage::Summary { .. } | ChatMessage::Report { .. } => {
            let blank = shown.as_str().is_some_and(|text| text.trim().is_empty());
            if !blank {
                list.push(json!({ "role": "user", "content": shown }));
            }
        }
        ChatMessage::Assistant {
            content,
            calls,
            original,
        } => {
            let blocks = match original {
                Some(original) if !stale => original.blocks.clone(),
                _ => plain(content, calls),
            };
            if !blocks.is_empty() {
                list.push(json!({ "role": "assistant", "content": blocks }));
            }
        }
        ChatMessage::Tool { call, failed, .. } => {
            let result = json!({
                "type": "tool_result",
                "tool_use_id": call,
                "content": shown,
                "is_error": failed,
            });
            let results = list
                .last_mut()
                .filter(|last| last["role"] == "user")
                .and_then(|last| last["content"].as_array_mut());
            match results {
                Some(results) => results.push(result),
                None => list.push(json!({ "role": "user", "content": [result] })),
            }
        }
    }
}

fn plain(content: &str, calls: &[Call]) -> Vec<Value> {
    let text = content.trim_end();
    let text = (!text.trim().is_empty()).then(|| json!({ "type": "text", "text": text }));
    let calls = calls.iter().map(|call| {
        json!({
            "type": "tool_use",
            "id": call.id,
            "name": call.name,
            "input": call.valid_input(),
        })
    });
    text.into_iter().chain(calls).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const MODEL: &str = "claude-opus-5-6";

    fn question<'a>(messages: &'a [ChatMessage], model: &'a str) -> Question<'a> {
        Question::plain(model, messages)
    }

    fn call(id: &str) -> Call {
        Call {
            id: id.into(),
            name: "read_file".into(),
            arguments: r#"{"path":"a.rs"}"#.into(),
        }
    }

    fn result(id: &str, content: &str) -> ChatMessage {
        ChatMessage::Tool {
            call: id.into(),
            content: content.into(),
            failed: false,
            pictures: Vec::new(),
        }
    }

    fn thought(before: &[ChatMessage], id: &str) -> ChatMessage {
        let follows = Talk::new(&question(before, MODEL)).follows;
        let call = call(id);
        let blocks = [
            vec![json!({ "type": "thinking", "thinking": "", "signature": id })],
            plain("", std::slice::from_ref(&call)),
        ];
        ChatMessage::Assistant {
            content: String::new(),
            calls: vec![call],
            original: Some(Original {
                model: MODEL.into(),
                follows,
                blocks: blocks.concat(),
            }),
        }
    }

    fn thoughts(messages: &[ChatMessage], model: &str) -> Vec<bool> {
        let talk = Talk::new(&question(messages, model));
        let list = talk.messages.as_array().unwrap().iter();
        let answers = list.filter(|m| m["role"] == "assistant");
        answers
            .map(|m| m["content"][0]["type"] == "thinking")
            .collect()
    }

    fn working() -> Vec<ChatMessage> {
        let mut talk = vec![ChatMessage::system("Be brief."), ChatMessage::user("Look")];
        for id in ["a", "b"] {
            talk.push(thought(&talk, id));
            talk.push(result(id, "fn main() {}"));
        }
        talk
    }

    #[test]
    fn thoughts_go_back_only_while_nothing_before_them_changed() {
        let talk = working();
        assert_eq!(thoughts(&talk, MODEL), [true, true]);
        assert_eq!(thoughts(&talk, "claude-haiku-5-5"), [false, false]);

        let mut shorter = talk.clone();
        shorter[3] = result("a", "removed");
        assert_eq!(thoughts(&shorter, MODEL), [false, false]);
        shorter.push(thought(&shorter, "c"));
        assert_eq!(thoughts(&shorter, MODEL), [false, false, true]);

        let mut other = talk;
        other[0] = ChatMessage::system("Be long.");
        assert_eq!(thoughts(&other, MODEL), [false, false]);
    }

    #[test]
    fn results_of_one_step_travel_together() {
        let talk = [
            ChatMessage::user("Look"),
            ChatMessage::Assistant {
                content: "I'll read both. ".into(),
                calls: vec![call("a"), call("b")],
                original: None,
            },
            result("a", "1"),
            result("b", "2"),
            ChatMessage::user("Go on"),
        ];
        let talk = Talk::new(&question(&talk, MODEL));
        let list = talk.messages.as_array().unwrap();
        assert_eq!(list.len(), 4);
        assert_eq!(list[1]["content"][0]["text"], "I'll read both.");
        assert_eq!(list[1]["content"][2]["input"]["path"], "a.rs");
        assert_eq!(list[2]["content"].as_array().unwrap().len(), 2);
        assert_eq!(list[2]["content"][1]["tool_use_id"], "b");
        assert_eq!(talk.messages().unwrap().len(), 4);
    }

    #[test]
    fn blank_messages_are_left_out() {
        let talk = [
            ChatMessage::user("Hi"),
            ChatMessage::assistant("  "),
            ChatMessage::user("Hello?"),
        ];
        let talk = Talk::new(&question(&talk, MODEL));
        assert_eq!(talk.messages.as_array().unwrap().len(), 2);
        assert!(talk.system.is_empty());
    }
}
