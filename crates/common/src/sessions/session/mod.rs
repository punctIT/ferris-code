pub(super) mod ask;
pub(super) mod ids;
pub(super) mod mode;

use serde::{Deserialize, Serialize};

use crate::{Choice, MessageId, Process, SessionId, SpentOn};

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
    Queued,
    Thinking,
    Working,
    Asleep,
    NeedsInput,
    Offline,
    LimitReached {
        seconds: u32,
    },
    Done,
}

impl Activity {
    pub fn is_busy(self) -> bool {
        matches!(
            self,
            Self::Queued
                | Self::Thinking
                | Self::Working
                | Self::Asleep
                | Self::NeedsInput
                | Self::Offline
                | Self::LimitReached { .. }
        )
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct BusyFor {
    pub seconds: u32,
    pub in_this_activity: u32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SessionSummary {
    pub id: SessionId,
    pub kind: SessionKind,
    pub title: String,
    pub pinned: bool,
    pub activity: Activity,
    pub workspace: Option<Workspace>,
    pub parent: Option<SessionId>,
    pub aside: bool,
    pub choice: Option<Choice>,
}

impl SessionSummary {
    pub fn is_helper(&self) -> bool {
        self.parent.is_some() && !self.aside
    }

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

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChangedBy {
    pub message: MessageId,
    pub files: u32,
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct SessionDetails {
    pub environment: String,
    pub providers_connected: u32,
    pub context_used: f32,
    pub changes: Vec<FileChange>,
    pub changed_by: Vec<ChangedBy>,
    pub processes: Vec<Process>,
    pub spent: Vec<SpentOn>,
}
