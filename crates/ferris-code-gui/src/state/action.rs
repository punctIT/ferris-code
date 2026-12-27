use std::sync::Arc;

use common::{
    AllowedModels, AskId, AskReply, Effort, GitWork, McpDraft, MessageId, PermissionMode, Picture,
    ProcessId, ProviderDraft, ProviderKind, ProviderUpdate, SearchEngine, SearchUpdate, SessionId,
    SessionKind, SignInStep, SubagentKind, WaitingId, Workspace,
};
use eframe::egui::ColorImage;

use crate::platform::web::Move;
use crate::state::TeamLook;
use crate::state::composer::Pick;
use crate::state::composer::suggestions::AppCommand;
use crate::state::popups::dialog::Dialog;
use crate::state::settings::{McpPage, SettingsPage};
use crate::state::side_panels::panels::DetailsList;
use crate::state::side_panels::preview::{PreviewKind, PreviewTab};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ToolKey {
    pub session: SessionId,
    pub message: MessageId,
    pub block: usize,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Action {
    NewSession,
    NewSessionIn(Option<Workspace>),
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
    Ask(Dialog),
    Delete(Vec<SessionId>),
    ShowFolder(String),
    History {
        forward: bool,
    },
    ToggleSidebar,
    ToggleDetails,
    TogglePreview,
    OpenPreview(PreviewKind),
    ShowFile(String),
    OpenBoard(Option<String>),
    ToggleWholePanel,
    ClosePreview(PreviewTab),
    OpenLink(String),
    OpenSite(String),
    OpenOutside(String),
    OpenAnywhere(String),
    OpenInProgram(String),
    ShowInFolder(String),
    ToggleAsWritten(String),
    OpenStudio,
    OpenWorkspaces,
    DistrustFolder(String),
    RemoveWorkspace {
        folder: String,
        sessions: Vec<SessionId>,
    },
    ReadDesigns,
    Write(String),
    StepInSite(Move),
    StopProcess(ProcessId),
    StopAgent(SessionId),
    OpenAside,
    NewAside,
    SendInSide(SessionId),
    CloseLineNote(String),
    SendLineNote {
        path: String,
        version: u64,
    },
    ChooseReader {
        session: SessionId,
        reader: Option<SessionId>,
    },
    LookAtTeam {
        session: SessionId,
        look: TeamLook,
    },
    SendToTeam(SessionId),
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
    SignInProvider {
        kind: ProviderKind,
        step: SignInStep,
    },
    SaveOwnProvider(ProviderDraft),
    RemoveOwnProvider(ProviderKind),
    ShowMcp(McpPage),
    SaveMcpServer(McpDraft),
    RemoveMcpServer(String),
    SwitchMcpServer {
        name: String,
        on: bool,
    },
    StartMcpServer(String),
    SignInMcpServer {
        name: String,
        step: SignInStep,
    },
    Send,
    Run(AppCommand),
    ReadPrompts,
    ReadUsage,
    LockCommands(bool),
    AllowAgentModels(AllowedModels),
    MakeTheme,
    RemoveTheme(String),
    ShowThemes,
    WatchReleases(bool),
    LookForRelease,
    UpdateSearch(SearchUpdate),
    ForgetSearchKey(SearchEngine),
    Compact(SessionId),
    Interrupt,
    SendWaiting {
        session: SessionId,
        message: WaitingId,
    },
    EditWaiting {
        session: SessionId,
        message: WaitingId,
    },
    DropWaiting {
        session: SessionId,
        message: WaitingId,
    },
    Reply {
        session: SessionId,
        ask: AskId,
        reply: AskReply,
    },
    SelectModel(String),
    SetUsualModel(String),
    SetUsualMode(PermissionMode),
    SetThinking(bool),
    SetEffort(Option<Effort>),
    NotYet(&'static str),
    CycleMode,
    AllowFullAuto {
        as_usual: bool,
    },
    Browse(Pick),
    PastePicture(Arc<ColorImage>),
    ShowPicture(Picture),
    SavePicture(Picture),
    CopyPicture(Picture),
    OpenFolder(Workspace),
    LeaveFolder,
    TrustFolder(Workspace),
    WorkInGit(String, GitWork),
    RefreshBranches,
    Detach(usize),
    ToggleGroup(String),
    ToggleList(DetailsList),
    ToggleTool(ToolKey),
    ToggleThinking(SessionId),
    Copy(String),
    CopyConversation(SessionId),
    Retry(SessionId),
}
