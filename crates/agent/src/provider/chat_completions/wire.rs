use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::provider::problem::Problem;
use crate::provider::{Call, ChatMessage, Question, ToolSpec, Usage};

#[derive(Serialize)]
pub(in crate::provider) struct Request<'a> {
    pub(super) model: &'a str,
    pub(in crate::provider) messages: Vec<Value>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    tools: Vec<Value>,
    stream: bool,
    stream_options: StreamOptions,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(in crate::provider) reasoning_effort: Option<&'static str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(in crate::provider) reasoning_format: Option<&'static str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(super) chat_template_kwargs: Option<Value>,
}

#[derive(Serialize)]
struct StreamOptions {
    include_usage: bool,
}

impl<'a> Request<'a> {
    pub(in crate::provider) fn new(question: Question<'a>) -> Self {
        Self {
            model: question.model,
            messages: question.messages.iter().map(message).collect(),
            tools: question.tools.iter().map(tool).collect(),
            stream: true,
            stream_options: StreamOptions {
                include_usage: true,
            },
            reasoning_effort: None,
            reasoning_format: None,
            chat_template_kwargs: None,
        }
    }
}

fn message(message: &ChatMessage) -> Value {
    match message {
        ChatMessage::System { content } => json!({ "role": "system", "content": content }),
        ChatMessage::User { content } | ChatMessage::Summary { content } => {
            json!({ "role": "user", "content": content })
        }
        ChatMessage::Assistant { content, calls, .. } if calls.is_empty() => {
            json!({ "role": "assistant", "content": content })
        }
        ChatMessage::Assistant { content, calls, .. } => json!({
            "role": "assistant",
            "content": (!content.is_empty()).then_some(content),
            "tool_calls": calls.iter().map(call).collect::<Vec<_>>(),
        }),
        ChatMessage::Tool { call, content, .. } => {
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
    pub content: Option<String>,
    pub tool_calls: Option<Vec<CallDelta>>,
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
