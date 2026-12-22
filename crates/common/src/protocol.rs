use serde::{Deserialize, Serialize};

use crate::{
    Activity, Block, FileView, FolderInfo, Message, MessageId, ModelInfo, PermissionMode, Process,
    ProcessId, ProviderInfo, ProviderKind, ProviderUpdate, SessionDetails, SessionId, SessionKind,
    SessionSummary, Workspace,
};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum ClientRequest {
    OpenSession(SessionId),
    NewSession {
        kind: SessionKind,
        workspace: Option<Workspace>,
        title: String,
    },
    SendPrompt {
        session: SessionId,
        text: String,
        model: String,
        mode: PermissionMode,
    },
    Interrupt(SessionId),
    StopProcess {
        session: SessionId,
        process: ProcessId,
    },
    ReadFolder(String),
    ReadFile {
        session: SessionId,
        path: String,
    },
    UpdateProvider(ProviderUpdate),
    ForgetProviderKey(ProviderKind),
    TestProvider(ProviderKind),
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Welcome {
    pub version: String,
    pub about: String,
    pub sessions: Vec<SessionSummary>,
    pub models: Vec<ModelInfo>,
    pub default_model: String,
    pub providers: Vec<ProviderInfo>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum ServerEvent {
    Welcome(Welcome),
    Sessions(Vec<SessionSummary>),
    Models(Vec<ModelInfo>),
    Providers(Vec<ProviderInfo>),
    SessionCreated(SessionSummary),
    SessionOpened {
        summary: SessionSummary,
        messages: Vec<Message>,
        details: SessionDetails,
    },
    MessageStarted {
        session: SessionId,
        message: Message,
    },
    BlockAdded {
        session: SessionId,
        message: MessageId,
        block: Block,
    },
    TextDelta {
        session: SessionId,
        message: MessageId,
        text: String,
    },
    BlockUpdated {
        session: SessionId,
        message: MessageId,
        index: usize,
        block: Block,
    },
    ActivityChanged {
        session: SessionId,
        activity: Activity,
    },
    DetailsChanged {
        session: SessionId,
        details: SessionDetails,
    },
    ProcessUpdated {
        session: SessionId,
        process: Process,
    },
    FolderRead(FolderInfo),
    FileRead {
        session: SessionId,
        file: FileView,
    },
    Error {
        session: Option<SessionId>,
        message: String,
    },
}
