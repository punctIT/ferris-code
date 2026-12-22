use serde::{Deserialize, Serialize};

use crate::{
    Activity, Ask, AskId, AskReply, Block, FileView, FolderInfo, HowToAnswer, Message, MessageId,
    ModelInfo, PermissionMode, Process, ProcessId, ProviderInfo, ProviderKind, ProviderUpdate,
    ProviderUsage, SessionDetails, SessionId, SessionKind, SessionSummary, SkillInfo, Workspace,
};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum ClientRequest {
    OpenSession(SessionId),
    RenameSession {
        session: SessionId,
        title: String,
    },
    PinSession {
        session: SessionId,
        pinned: bool,
    },
    DeleteSession(SessionId),
    NewSession {
        kind: SessionKind,
        workspace: Option<Workspace>,
        title: String,
    },
    SendPrompt {
        session: SessionId,
        text: String,
        how: HowToAnswer,
    },
    Retry {
        session: SessionId,
        how: HowToAnswer,
    },
    Compact {
        session: SessionId,
        how: HowToAnswer,
    },
    Interrupt(SessionId),
    SetMode {
        session: SessionId,
        mode: PermissionMode,
    },
    UndoChanges {
        session: SessionId,
        message: MessageId,
    },
    Reply {
        session: SessionId,
        ask: AskId,
        reply: AskReply,
    },
    StopProcess {
        session: SessionId,
        process: ProcessId,
    },
    ReadFolder(String),
    TrustFolder(String),
    ReadSkills(Option<String>),
    ReadFile {
        session: SessionId,
        path: String,
    },
    UpdateProvider(ProviderUpdate),
    ForgetProviderKey(ProviderKind),
    TestProvider(ProviderKind),
    ReadUsage,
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
    Models {
        models: Vec<ModelInfo>,
        default_model: String,
    },
    Providers(Vec<ProviderInfo>),
    SessionCreated(SessionSummary),
    SessionChanged(SessionSummary),
    SessionDeleted(SessionId),
    SessionOpened {
        summary: SessionSummary,
        messages: Vec<Message>,
        details: SessionDetails,
        asks: Vec<Ask>,
    },
    MessageStarted {
        session: SessionId,
        message: Message,
    },
    MessageChanged {
        session: SessionId,
        message: Message,
    },
    MessageRemoved {
        session: SessionId,
        message: MessageId,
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
    AskOpened {
        session: SessionId,
        ask: Ask,
    },
    AskClosed {
        session: SessionId,
        ask: AskId,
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
    UsageRead(Vec<ProviderUsage>),
    FolderRead(FolderInfo),
    SkillsRead {
        folder: Option<String>,
        skills: Vec<SkillInfo>,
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
