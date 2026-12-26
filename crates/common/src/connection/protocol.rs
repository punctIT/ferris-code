use serde::{Deserialize, Serialize};

use crate::{
    Activity, AllowedModels, Ask, AskId, AskReply, Block, BusyFor, Choice, CommandLock, DesignInfo,
    Earlier, FileView, FolderInfo, GitDone, GitState, GitWork, HowToAnswer, Letter, McpDraft,
    McpServer, Message, MessageId, ModelInfo, NoFile, PageSeen, PageWish, Process, ProcessId,
    Prompts, ProviderDraft, ProviderInfo, ProviderKind, ProviderUpdate, ProviderUsage, ReleaseInfo,
    SearchEngine, SearchInfo, SearchUpdate, SessionDetails, SessionId, SessionKind, SessionSummary,
    SignInStep, TeamChange, TeamSoFar, WaitingId, WaitingMessage, Wanted, Workspace, WorkspaceInfo,
};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum ClientRequest {
    OpenSession(SessionId),
    ReadEarlier {
        session: SessionId,
        before: MessageId,
        wanted: Wanted,
    },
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
        pictures: Vec<String>,
        how: HowToAnswer,
    },
    TellTeam {
        session: SessionId,
        to: Option<SessionId>,
        text: String,
        how: HowToAnswer,
    },
    SendWaiting {
        session: SessionId,
        message: WaitingId,
    },
    DropWaiting {
        session: SessionId,
        message: WaitingId,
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
    StartAside {
        session: SessionId,
        title: String,
        text: String,
        how: HowToAnswer,
    },
    Choose {
        session: SessionId,
        choice: Choice,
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
    PageSeen {
        session: SessionId,
        page: Result<PageSeen, String>,
    },
    ReadFolder(String),
    TrustFolder(String),
    DistrustFolder(String),
    ReadWorkspaces,
    ReadGit(String),
    WorkInGit {
        folder: String,
        work: GitWork,
    },
    ReadPrompts(Option<String>),
    ReadFile {
        session: SessionId,
        path: String,
        anywhere: bool,
    },
    SavePage {
        session: SessionId,
        path: String,
        text: String,
        version: u64,
    },
    ReadDesigns(SessionId),
    PlaceDesign {
        session: SessionId,
        path: String,
        at: [i32; 2],
    },
    UpdateProvider(ProviderUpdate),
    ForgetProviderKey(ProviderKind),
    TestProvider(ProviderKind),
    SignInProvider {
        kind: ProviderKind,
        step: SignInStep,
    },
    SaveOwnProvider(ProviderDraft),
    RemoveOwnProvider(ProviderKind),
    ReadUsage,
    LockCommands(bool),
    AllowAgentModels(AllowedModels),
    WatchReleases(bool),
    LookForRelease,
    UpdateSearch(SearchUpdate),
    ForgetSearchKey(SearchEngine),
    ReadMcpServers(Option<String>),
    SaveMcpServer {
        folder: Option<String>,
        draft: McpDraft,
    },
    RemoveMcpServer(String),
    SwitchMcpServer {
        folder: Option<String>,
        name: String,
        on: bool,
    },
    StartMcpServer {
        folder: Option<String>,
        name: String,
    },
    SignInMcpServer {
        folder: Option<String>,
        name: String,
        step: SignInStep,
    },
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Welcome {
    pub version: String,
    pub about: String,
    pub sessions: Vec<SessionSummary>,
    pub models: Vec<ModelInfo>,
    pub default_model: String,
    pub providers: Vec<ProviderInfo>,
    pub search: SearchInfo,
    pub lock: CommandLock,
    pub agent_models: AllowedModels,
    pub releases: ReleaseInfo,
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
    Search(SearchInfo),
    Lock(CommandLock),
    AgentModels(AllowedModels),
    Releases(ReleaseInfo),
    SessionCreated(SessionSummary),
    AsideStarted {
        session: SessionId,
        aside: SessionId,
    },
    SessionChanged(SessionSummary),
    SessionDeleted(SessionId),
    SessionOpened {
        summary: SessionSummary,
        messages: Vec<Message>,
        earlier: Box<Earlier>,
        details: SessionDetails,
        team: Box<TeamSoFar>,
        asks: Vec<Ask>,
        waiting: Vec<WaitingMessage>,
        busy: BusyFor,
    },
    EarlierRead {
        session: SessionId,
        before: MessageId,
        messages: Vec<Message>,
        left: u32,
    },
    WaitingChanged {
        session: SessionId,
        waiting: Vec<WaitingMessage>,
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
    LetterWritten {
        session: SessionId,
        letter: Letter,
    },
    TeamTasksChanged {
        session: SessionId,
        change: TeamChange,
    },
    AskOpened {
        session: SessionId,
        ask: Ask,
    },
    AskClosed {
        session: SessionId,
        ask: AskId,
    },
    PageWanted {
        session: SessionId,
        wish: PageWish,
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
    WorkspacesRead(Vec<WorkspaceInfo>),
    GitRead {
        folder: String,
        state: Result<Option<GitState>, String>,
    },
    GitDone {
        folder: String,
        done: Result<GitDone, String>,
    },
    PromptsRead {
        folder: Option<String>,
        prompts: Prompts,
    },
    FileRead {
        session: SessionId,
        path: String,
        file: Result<FileView, NoFile>,
    },
    DesignsRead {
        session: SessionId,
        designs: Vec<DesignInfo>,
    },
    McpServers {
        folder: Option<String>,
        servers: Vec<McpServer>,
    },
    OwnProviderSaved(ProviderKind),
    OwnProviderRefused(String),
    McpServerSaved(String),
    SignInPage(String),
    McpServerRefused(String),
    Error {
        session: Option<SessionId>,
        message: String,
    },
}
