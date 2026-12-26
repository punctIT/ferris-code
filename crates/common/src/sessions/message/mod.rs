pub(super) mod earlier;
pub(super) mod mention;
pub(super) mod pages;
pub(super) mod picture;

use serde::{Deserialize, Serialize};

use crate::{Letter, MessageId, Picture, ProviderKind, Subagent, WaitingId};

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

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ToolKind {
    Read,
    List,
    Search,
    Write,
    Edit,
    Command,
    Check,
    Ask,
    Skill,
    Plan,
    Summary,
    Connect,
    Mcp,
    Web,
    SearchWeb,
    Show,
    See,
    Use,
    Draw,
    Message,
}

impl ToolKind {
    pub fn label(self) -> &'static str {
        match self {
            Self::Read => "Read",
            Self::List => "List",
            Self::Search => "Search",
            Self::Write => "Write",
            Self::Edit => "Edit",
            Self::Command => "Run",
            Self::Check => "Check",
            Self::Ask => "Asked",
            Self::Skill => "Skill",
            Self::Plan => "Plan",
            Self::Summary => "Summary",
            Self::Connect => "Connect",
            Self::Mcp => "MCP",
            Self::Web => "Web",
            Self::SearchWeb => "Web search",
            Self::Show => "Show",
            Self::See => "Look",
            Self::Use => "Use",
            Self::Draw => "Draw",
            Self::Message => "Message",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ToolStatus {
    Waiting,
    Running,
    Passed,
    Failed,
    Denied,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ToolCall {
    pub kind: ToolKind,
    pub target: String,
    pub status: ToolStatus,
    pub note: Option<String>,
    pub output: ToolOutput,
}

impl ToolCall {
    pub fn diff_stats(&self) -> Option<(u32, u32)> {
        match &self.output {
            ToolOutput::Diff(diff) => Some((diff.added, diff.removed)),
            _ => None,
        }
    }

    pub fn may_have_changed_files(&self) -> bool {
        match self.kind {
            ToolKind::Write | ToolKind::Edit => self.status == ToolStatus::Passed,
            ToolKind::Command => matches!(self.status, ToolStatus::Passed | ToolStatus::Failed),
            _ => false,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum ToolOutput {
    None,
    Diff(Diff),
    Terminal(Vec<String>),
    Text(Vec<String>),
    Markdown(String),
    Picture(Picture),
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct Diff {
    pub lines: Vec<DiffLine>,
    pub added: u32,
    pub removed: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum DiffLineKind {
    Context,
    Added,
    Removed,
    Gap,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DiffLine {
    pub kind: DiffLineKind,
    pub number: u32,
    pub text: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum TaskState {
    Pending,
    Active,
    Done,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Task {
    pub label: String,
    pub state: TaskState,
}
