use common::client::store::PlanId;
use common::{
    AskId, AskReply, Effort, MessageId, PermissionMode, ProcessId, ProviderKind, ProviderUpdate,
    SessionId, SessionKind, SignInStep, WaitingId, Workspace,
};

use crate::desk::Command;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct BlockKey {
    pub session: SessionId,
    pub message: MessageId,
    pub block: usize,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Action {
    Run(Command),
    Ask(Dialog),
    SetKind(SessionKind),
    SwapKind,
    NewSession,
    NewIn(String),
    Fold(String),
    ShowAll(String),
    Open(SessionId),
    LookInto(SessionId),
    GoBack,
    Send(String),
    Reply {
        session: SessionId,
        ask: AskId,
        reply: AskReply,
    },
    Interrupt,
    Poke,
    Retry,
    Undo(MessageId),
    Rename(SessionId, String),
    Delete(SessionId),
    NextMode,
    SetMode(PermissionMode),
    UseFullAuto,
    ChooseModel(String),
    ChooseEffort(Option<Effort>),
    ShowThinking,
    Toggle(BlockKey),
    SendWaiting(WaitingId),
    DropWaiting(WaitingId),
    StopProcess(ProcessId),
    OpenFolder(String),
    Trust(Workspace),
    LeaveFolder,
    SaveProvider(ProviderUpdate),
    ForgetKey(ProviderKind),
    TestProvider(ProviderKind),
    SignIn(ProviderKind, SignInStep),
    SwitchServer(String, bool),
    StartServer(String),
    SignInServer(String),
    OpenLink(String),
    Copy(String),
    Say(&'static str),
}

#[derive(Debug, Clone, PartialEq)]
pub enum Dialog {
    Models,
    Efforts,
    Modes,
    Sessions,
    Folder,
    AnyFolder,
    Trust(Workspace),
    FullAuto,
    Rename(SessionId, String),
    Delete(SessionId, String),
    Undo(MessageId, u32),
    Providers,
    Provider(ProviderKind),
    Usage,
    Agents,
    Skills,
    Servers,
    Team,
    Changes,
    Process(ProcessId),
    Plan(SessionId, PlanId),
    Help,
    Leave,
}
