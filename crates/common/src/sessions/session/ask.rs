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
        match self {
            Self::Plan => match reply {
                AskReply::AllowOnce => Some(PermissionMode::AskBeforeEdits),
                AskReply::AllowInSession => Some(PermissionMode::AutoAcceptEdits),
                AskReply::AllowAlways => Some(PermissionMode::FullAuto),
                AskReply::Deny { .. } | AskReply::Answer(_) => None,
            },
            Self::Permission(permission) if permission.concern == Concern::ChangesFiles => {
                let from_now_on = matches!(reply, AskReply::AllowInSession | AskReply::AllowAlways);
                from_now_on.then_some(PermissionMode::AutoAcceptEdits)
            }
            Self::Permission(_) | Self::Question(_) => None,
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
    RunsOnline,
    WantsInternet,
    LockStoppedIt,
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
