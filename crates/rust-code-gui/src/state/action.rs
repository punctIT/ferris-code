use common::{
    AskId, AskReply, McpDraft, MessageId, PermissionMode, ProcessId, ProviderKind, ProviderUpdate,
    SessionId, SessionKind, SubagentKind, WaitingId, Workspace,
};

use crate::platform::web::Move;
use crate::state::composer::Pick;
use crate::state::panels::DetailsList;
use crate::state::preview::{PreviewKind, PreviewTab};
use crate::state::settings::{McpPage, SettingsPage};
use crate::state::suggestions::AppCommand;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ToolKey {
    pub session: SessionId,
    pub message: MessageId,
    pub block: usize,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Action {
    NewSession,
    OpenSession(SessionId),
    SetKind(SessionKind),
    AskToRename(SessionId),
    Rename {
        session: SessionId,
        title: String,
    },
    Pin {
        session: SessionId,
        pinned: bool,
    },
    AskToDelete(SessionId),
    Delete(SessionId),
    ShowFolder(String),
    History {
        forward: bool,
    },
    ToggleSidebar,
    ToggleDetails,
    TogglePreview,
    OpenPreview(PreviewKind),
    ClosePreview(PreviewTab),
    OpenLink(String),
    OpenSite(String),
    OpenOutside(String),
    StepInSite(Move),
    StopProcess(ProcessId),
    StopAgent(SessionId),
    SetAgentModel {
        kind: SubagentKind,
        model: Option<String>,
    },
    AskToUndo(MessageId),
    Undo {
        session: SessionId,
        message: MessageId,
    },
    ToggleSearch,
    OpenSettings(Option<SettingsPage>),
    SetZoom(f32),
    Quit,
    SetMode(PermissionMode),
    UpdateProvider(ProviderUpdate),
    ForgetProviderKey(ProviderKind),
    TestProvider(ProviderKind),
    ShowMcp(McpPage),
    SaveMcpServer(McpDraft),
    RemoveMcpServer(String),
    SwitchMcpServer {
        name: String,
        on: bool,
    },
    StartMcpServer(String),
    Send,
    Run(AppCommand),
    ReadPrompts,
    ReadUsage,
    Compact(SessionId),
    Interrupt,
    SendWaiting(WaitingId),
    EditWaiting(WaitingId),
    DropWaiting(WaitingId),
    Reply {
        session: SessionId,
        ask: AskId,
        reply: AskReply,
    },
    SelectModel(String),
    SetThinking(bool),
    NotYet(&'static str),
    CycleMode,
    Browse(Pick),
    OpenFolder(Workspace),
    LeaveFolder,
    TrustFolder(Workspace),
    SelectBranch(String),
    RefreshBranches,
    Detach(usize),
    ToggleGroup(String),
    ToggleList(DetailsList),
    ToggleTool(ToolKey),
    Copy(String),
    Retry,
}
