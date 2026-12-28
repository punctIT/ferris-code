pub(super) mod earlier;
pub(super) mod mention;
pub(super) mod pages;
pub(super) mod picture;
pub(super) mod tool_call;

use serde::{Deserialize, Serialize};

use crate::{
    Letter, MessageId, Picture, ProviderKind, Subagent, Task, ToolCall, ToolKind, ToolOutput,
    WaitingId,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Role {
    User,
    Assistant,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Message {
    pub id: MessageId,
    pub role: Role,
    pub blocks: Vec<Block>,
}

impl Message {
    pub fn user(id: MessageId, text: impl Into<String>) -> Self {
        Self {
            id,
            role: Role::User,
            blocks: vec![Block::Text(text.into())],
        }
    }

    pub fn plain_text(&self) -> String {
        let mut out = String::new();
        for block in &self.blocks {
            match block {
                Block::Text(t) => out.push_str(t),
                Block::Code { code, .. } => {
                    out.push_str("```\n");
                    out.push_str(code);
                    out.push_str("\n```");
                }
                Block::Tool(ToolCall {
                    kind: ToolKind::Plan,
                    output: ToolOutput::Markdown(plan),
                    ..
                }) => out.push_str(plan),
                _ => continue,
            }
            out.push_str("\n\n");
        }
        out.trim_end().to_owned()
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WaitingMessage {
    pub id: WaitingId,
    pub text: String,
    pub pictures: Vec<Picture>,
    pub now: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Block {
    Text(String),
    Thoughts(Thoughts),
    Picture(Picture),
    Code { lang: String, code: String },
    Tool(ToolCall),
    Agent(Subagent),
    Letter(Letter),
    Tasks(Vec<Task>),
    Notice(Notice),
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct Thoughts {
    pub text: String,
    pub seconds: Option<u32>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Notice {
    pub text: String,
    pub remedy: Option<Remedy>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Remedy {
    TryAgain,
    CheckProviders,
    SeeUsage(ProviderKind),
}
