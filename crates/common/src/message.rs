//! Mesajele dintr-o conversație. Un mesaj e o listă de blocuri
//! (text, cod, apeluri de unelte, listă de pași).

use serde::{Deserialize, Serialize};

use crate::MessageId;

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
    /// Un mesaj de la utilizator cu un singur bloc de text.
    pub fn user(id: MessageId, text: impl Into<String>) -> Self {
        Self {
            id,
            role: Role::User,
            blocks: vec![Block::Text(text.into())],
        }
    }

    /// Tot textul simplu din mesaj (pentru copiere).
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
                _ => continue,
            }
            out.push_str("\n\n");
        }
        out.trim_end().to_owned()
    }
}

/// O bucată dintr-un mesaj.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Block {
    /// Text; porțiunile între `backticks` se afișează ca cod inline.
    Text(String),
    /// Un bloc de cod cu limbajul lui.
    Code { lang: String, code: String },
    /// Un apel de unealtă (scriere de fișier, comandă etc.).
    Tool(ToolCall),
    /// Lista de pași a agentului.
    Tasks(Vec<Task>),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ToolKind {
    Read,
    Write,
    Edit,
    Bash,
    Search,
}

impl ToolKind {
    pub fn label(self) -> &'static str {
        match self {
            Self::Read => "Read",
            Self::Write => "Write",
            Self::Edit => "Edit",
            Self::Bash => "Bash",
            Self::Search => "Search",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ToolStatus {
    Running,
    Passed,
    Failed,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ToolCall {
    pub kind: ToolKind,
    /// Fișierul sau comanda.
    pub target: String,
    pub status: ToolStatus,
    pub output: ToolOutput,
}

impl ToolCall {
    /// Câte linii adaugă / scoate (pentru `+12` din dreapta rândului).
    pub fn diff_stats(&self) -> Option<(usize, usize)> {
        match &self.output {
            ToolOutput::Diff(lines) => Some((
                lines
                    .iter()
                    .filter(|l| l.kind == DiffLineKind::Added)
                    .count(),
                lines
                    .iter()
                    .filter(|l| l.kind == DiffLineKind::Removed)
                    .count(),
            )),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum ToolOutput {
    None,
    Diff(Vec<DiffLine>),
    /// Liniile scoase de o comandă.
    Terminal(Vec<String>),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum DiffLineKind {
    Context,
    Added,
    Removed,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DiffLine {
    pub kind: DiffLineKind,
    /// Numărul liniei în fișierul nou (sau vechi, pentru cele scoase).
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
