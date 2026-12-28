use serde::{Deserialize, Serialize};

use crate::Picture;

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
