use serde::{Deserialize, Serialize};

use crate::{PermissionMode, SessionId, ToolKind, ToolOutput};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub struct AskId(pub u64);

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Ask {
    pub id: AskId,
    pub about: AskAbout,
    pub from: Option<AskedBy>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AskedBy {
    pub session: SessionId,
    pub title: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum AskAbout {
    Permission(Permission),
    Question(Question),
    Plan,
}

impl AskAbout {
    pub fn mode_after(&self, reply: &AskReply) -> Option<PermissionMode> {
        let changes_files = match self {
            Self::Permission(permission) => permission.concern == Concern::ChangesFiles,
            Self::Question(_) => false,
            Self::Plan => true,
        };
        match reply {
            AskReply::AllowInSession | AskReply::AllowAlways if changes_files => {
                Some(PermissionMode::AutoAcceptEdits)
            }
            AskReply::AllowOnce if *self == Self::Plan => Some(PermissionMode::AskBeforeEdits),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Permission {
    pub kind: ToolKind,
    pub target: String,
    pub concern: Concern,
    pub preview: ToolOutput,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Concern {
    OutsideFolder,
    MayHoldSecrets,
    ChangesFiles,
    RunsCommand,
    RunsLocked,
    StartsServer,
    UsesServer,
    OpensSite,
    OpensNearby,
    SearchesWeb,
    SeesPage,
    UsesPage,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Question {
    pub text: String,
    pub options: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum AskReply {
    AllowOnce,
    AllowInSession,
    AllowAlways,
    Deny { why: Option<String> },
    Answer(String),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct CommandLock {
    pub possible: bool,
    pub on: bool,
}
