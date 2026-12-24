use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};

use crate::pictures::Seen;
use crate::provider::failure::problem::Problem;
use crate::provider::message::shown_pictures::Viewer;
use crate::provider::{Call, ChatMessage, Question, ToolSpec, Usage};

const FROM_TOOLS: &str = "[The pictures that the tools gave]";

#[derive(Serialize)]
pub(in crate::provider) struct Request<'a> {
    pub(super) model: &'a str,
    pub(in crate::provider) messages: Vec<Value>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    tools: Vec<Value>,
    stream: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(in crate::provider) stream_options: Option<StreamOptions>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(in crate::provider) reasoning_effort: Option<&'static str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(in crate::provider) reasoning_format: Option<&'static str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(super) chat_template_kwargs: Option<Value>,
    #[serde(flatten)]
    more: Map<String, Value>,
}

#[derive(Serialize)]
pub(in crate::provider) struct StreamOptions {
    include_usage: bool,
}

impl<'a> Request<'a> {
    pub(in crate::provider) fn new(question: Question<'a>, most_pictures: usize) -> Self {
        Self {
            model: question.model,
            messages: messages(&question, most_pictures),
            tools: question.tools.iter().map(tool).collect(),
            stream: true,
            stream_options: Some(StreamOptions {
                include_usage: true,
            }),
            reasoning_effort: None,
            reasoning_format: None,
            chat_template_kwargs: None,
            more: Map::new(),
        }
    }

    pub(in crate::provider) fn set(&mut self, name: &str, value: Value) {
        self.more.insert(name.to_owned(), value);
    }

    pub(in crate::provider) fn each_answer(
        &mut self,
        known: &[ChatMessage],
        mut change: impl FnMut(&mut Value, &ChatMessage),
    ) {
        let written = self.messages.iter_mut();
        let written = written.filter(|message| message["role"] == "assistant");
        let known = known.iter();
        let known = known.filter(|message| matches!(message, ChatMessage::Assistant { .. }));
        for (message, known) in written.zip(known) {
            change(message, known);
        }
    }

    pub(in crate::provider) fn leave_out_blanks(&mut self) {
        self.messages.retain(says_something);
    }

    pub(in crate::provider) fn join_questions(&mut self) {
        let messages = std::mem::take(&mut self.messages);
        for mut message in messages {
            let from_user = message["role"] == "user";
            let last = self.messages.last_mut().filter(|_| from_user);
            if let Some(last) = last.filter(|last| last["role"] == "user") {
                let (before, after) = (last["content"].take(), message["content"].take());
                last["content"] = together(before, after);
            } else {
                self.messages.push(message);
            }
        }
    }

    pub(in crate::provider) fn take_turns(&mut self) {
        let messages = std::mem::take(&mut self.messages);
        for message in messages {
            let after_a_tool = self
                .messages
                .last()
                .is_some_and(|last| last["role"] == "tool");
            if after_a_tool && message["role"] == "user" {
                let between = json!({ "role": "assistant", "content": "Done." });
                self.messages.push(between);
            }
            self.messages.push(message);
        }
    }
}

fn together(before: Value, after: Value) -> Value {
    match (before, after) {
        (Value::String(before), Value::String(after)) => format!("{before}\n\n{after}").into(),
        (before, after) => {
            let parts = [before, after]
                .into_iter()
                .flat_map(|content| match content {
                    Value::Array(parts) => parts,
                    text => vec![json!({ "type": "text", "text": text })],
                });
            parts.collect::<Vec<_>>().into()
        }
    }
}

fn says_something(message: &Value) -> bool {
    let blank = match &message["content"] {
        Value::String(text) => text.trim().is_empty(),
        content => content.is_null(),
    };
    message["role"] != "assistant" || !blank || !message["tool_calls"].is_null()
}

fn messages(question: &Question<'_>, most_pictures: usize) -> Vec<Value> {
    let mut viewer = Viewer::new(question, most_pictures);
    let mut from_tools = Vec::new();
    let mut list = Vec::new();
    for known in question.messages {
        let shown = viewer.show(known);
        if matches!(known, ChatMessage::Tool { .. }) {
            list.push(message(known, shown.text.into()));
            from_tools.extend(shown.pictures);
        } else {
            show_from_tools(&mut from_tools, &mut list);
            list.push(message(known, content(shown.text, &shown.pictures)));
        }
    }
    show_from_tools(&mut from_tools, &mut list);
    list
}

fn show_from_tools(pictures: &mut Vec<Seen>, list: &mut Vec<Value>) {
    if !pictures.is_empty() {
        let content = content(FROM_TOOLS.into(), pictures);
        list.push(json!({ "role": "user", "content": content }));
        pictures.clear();
    }
}

fn content(text: String, pictures: &[Seen]) -> Value {
    if pictures.is_empty() {
        return text.into();
    }
    let mut parts = vec![json!({ "type": "text", "text": text })];
    parts.extend(pictures.iter().map(|seen| {
        let address = seen.as_address();
        json!({ "type": "image_url", "image_url": { "url": address } })
    }));
    parts.into()
}

fn message(message: &ChatMessage, content: Value) -> Value {
    match message {
        ChatMessage::System { .. } => json!({ "role": "system", "content": content }),
        ChatMessage::User { .. } | ChatMessage::Summary { .. } | ChatMessage::Report { .. } => {
            json!({ "role": "user", "content": content })
        }
        ChatMessage::Assistant { calls, .. } if calls.is_empty() => {
            json!({ "role": "assistant", "content": content })
        }
        ChatMessage::Assistant { content, calls, .. } => json!({
            "role": "assistant",
            "content": (!content.is_empty()).then_some(content),
            "tool_calls": calls.iter().map(call).collect::<Vec<_>>(),
        }),
        ChatMessage::Tool { call, .. } => {
            json!({ "role": "tool", "tool_call_id": call, "content": content })
        }
    }
}

fn call(call: &Call) -> Value {
    json!({
        "id": call.id,
        "type": "function",
        "function": { "name": call.name, "arguments": call.valid_input().to_string() },
    })
}

fn tool(tool: &ToolSpec) -> Value {
    json!({
        "type": "function",
        "function": {
            "name": tool.name,
            "description": tool.description,
            "parameters": tool.parameters,
        },
    })
}

#[derive(Debug, Clone, Copy, Deserialize)]
pub(super) struct Counted {
    #[serde(default)]
    prompt_tokens: u32,
    #[serde(default)]
    completion_tokens: u32,
    #[serde(default)]
    total_tokens: u32,
    prompt_tokens_details: Option<Details>,
}

#[derive(Debug, Clone, Copy, Deserialize)]
struct Details {
    cached_tokens: Option<u32>,
}

impl From<Counted> for Usage {
    fn from(counted: Counted) -> Self {
        let details = counted.prompt_tokens_details;
        let with_thoughts = counted.total_tokens.saturating_sub(counted.prompt_tokens);
        Self {
            sent: counted.prompt_tokens,
            reused: details.and_then(|d| d.cached_tokens).unwrap_or(0),
            answered: counted.completion_tokens.max(with_thoughts),
        }
    }
}

#[derive(Deserialize)]
pub(super) struct Chunk {
    #[serde(default)]
    pub choices: Vec<Choice>,
    pub usage: Option<Counted>,
    pub x_groq: Option<Extra>,
    pub error: Option<Problem>,
}

#[derive(Deserialize)]
pub(super) struct Extra {
    pub usage: Option<Counted>,
}

#[derive(Deserialize)]
pub(super) struct Choice {
    #[serde(default)]
    pub delta: Delta,
    pub finish_reason: Option<String>,
}

#[derive(Default, Deserialize)]
pub(super) struct Delta {
    pub content: Option<Said>,
    pub reasoning_content: Option<String>,
    pub reasoning: Option<Value>,
    pub reasoning_details: Option<Vec<Value>>,
    pub tool_calls: Option<Vec<CallDelta>>,
}

impl Delta {
    pub fn thoughts(&self) -> String {
        let apart = self.reasoning_content.as_deref();
        let apart = apart.or_else(|| self.reasoning.as_ref()?.as_str());
        if let Some(apart) = apart {
            return apart.to_owned();
        }
        let said = self.content.as_ref().map(Said::thoughts);
        let details = self.reasoning_details.iter().flatten();
        let details = details.filter_map(|d| d["text"].as_str().or(d["summary"].as_str()));
        said.into_iter().chain(details.map(str::to_owned)).collect()
    }
}

#[derive(Deserialize)]
#[serde(untagged)]
pub(super) enum Said {
    Words(String),
    Parts(Vec<Value>),
}

impl Said {
    pub fn thoughts(&self) -> String {
        let Self::Parts(parts) = self else {
            return String::new();
        };
        let thoughts = parts.iter().filter_map(|part| part["thinking"].as_array());
        thoughts.map(|parts| text_in(parts)).collect()
    }

    pub fn answer(self) -> String {
        match self {
            Self::Words(words) => words,
            Self::Parts(parts) => text_in(&parts),
        }
    }
}

fn text_in(parts: &[Value]) -> String {
    let parts = parts.iter().filter(|part| part["type"] == "text");
    parts.filter_map(|part| part["text"].as_str()).collect()
}

#[derive(Deserialize)]
pub(super) struct CallDelta {
    #[serde(default)]
    pub index: usize,
    pub id: Option<String>,
    pub function: Option<FunctionDelta>,
    pub extra_content: Option<Value>,
}

#[derive(Default, Deserialize)]
pub(super) struct FunctionDelta {
    pub name: Option<String>,
    pub arguments: Option<String>,
}
