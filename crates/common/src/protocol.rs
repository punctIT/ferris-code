use serde::{Deserialize, Serialize};

use crate::{
    Activity, Block, FileView, Message, MessageId, ModelInfo, PermissionMode, Process, ProcessId,
    ProviderInfo, ProviderKind, ProviderUpdate, SessionDetails, SessionId, SessionKind,
    SessionSummary, Workspace,
};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum ClientRequest {
    Hello,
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
    ReadFile {
        session: SessionId,
        path: String,
    },
    UpdateProvider(ProviderUpdate),
    ForgetProviderKey(ProviderKind),
    TestProvider(ProviderKind),
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum ServerEvent {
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
    FileRead {
        session: SessionId,
        file: FileView,
    },
    Error {
        session: Option<SessionId>,
        message: String,
    },
}
