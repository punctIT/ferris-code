use serde::{Deserialize, Serialize};

use crate::{Process, SessionId};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub enum SessionKind {
    #[default]
    Code,
    Chat,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Workspace {
    pub folder: String,
    pub branch: Option<String>,
}

impl Workspace {
    pub fn short_name(&self) -> String {
        let name = self
            .folder
            .trim_end_matches(['/', '\\'])
            .rsplit(['/', '\\'])
            .next()
            .unwrap_or(&self.folder);
        format!("{name}/")
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub enum Activity {
    #[default]
    Idle,
    Thinking,
    Working,
    NeedsInput,
    Done,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SessionSummary {
    pub id: SessionId,
    pub kind: SessionKind,
    pub title: String,
    pub pinned: bool,
    pub activity: Activity,
    pub workspace: Option<Workspace>,
}

impl SessionSummary {
    pub fn group_label(&self) -> String {
        if self.pinned {
            "pinned".to_owned()
        } else if let Some(ws) = &self.workspace {
            ws.short_name()
        } else {
            "recents".to_owned()
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FileChange {
    pub path: String,
    pub added: u32,
    pub removed: u32,
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct SessionDetails {
    pub environment: String,
    pub providers_connected: u32,
    pub context_used: f32,
    pub changes: Vec<FileChange>,
    pub processes: Vec<Process>,
}
