use common::{
    MessageId, PermissionMode, ProcessId, ProviderKind, ProviderUpdate, SessionId, SessionKind,
    Workspace,
};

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
    History { forward: bool },
    ToggleSidebar,
    ToggleDetails,
    TogglePreview,
    OpenPreview(PreviewKind),
    ClosePreview(PreviewTab),
    StopProcess(ProcessId),
    ToggleSearch,
    OpenSettings(Option<SettingsPage>),
    SetZoom(f32),
    Quit,
    SetMode(PermissionMode),
    UpdateProvider(ProviderUpdate),
    ForgetProviderKey(ProviderKind),
    TestProvider(ProviderKind),
    Send,
    Interrupt,
    SelectModel(String),
    CycleMode,
    Browse(Pick),
    OpenFolder(Workspace),
    SelectBranch(String),
    RefreshBranches,
    Detach(usize),
    ToggleGroup(String),
    ToggleTool(ToolKey),
    Copy(String),
    Retry,
}
