use common::{
    AskId, AskReply, MessageId, PermissionMode, ProcessId, ProviderKind, ProviderUpdate, SessionId,
    SessionKind, Workspace,
};

use crate::state::commands::AppCommand;
use crate::state::composer::Pick;
use crate::state::preview::{PreviewKind, PreviewTab};
use crate::state::settings::SettingsPage;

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
    StopProcess(ProcessId),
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
    Send,
    Run(AppCommand),
    ReadSkills,
    ReadUsage,
    Compact(SessionId),
    Interrupt,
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
    ToggleTool(ToolKey),
    Copy(String),
    Retry,
}
