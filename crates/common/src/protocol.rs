//! Protocolul dintre un frontend și `service`.
//!
//! Frontend-ul trimite [`ClientRequest`], service-ul răspunde cu un șir de [`ServerEvent`].
//! Răspunsurile modelului vin în bucăți (stream), ca GUI-ul să le arate pe măsură ce sosesc.

use serde::{Deserialize, Serialize};

use crate::{
    Activity, Block, FileView, Message, MessageId, ModelInfo, PermissionMode, Process, ProcessId,
    SessionDetails, SessionId, SessionKind, SessionSummary, Workspace,
};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum ClientRequest {
    /// Lista de sesiuni și de modele (la pornire).
    Hello,
    OpenSession(SessionId),
    /// O sesiune nouă; primul mesaj vine imediat după, cu [`ClientRequest::SendPrompt`].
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
    /// Oprește ce face agentul acum (Esc).
    Interrupt(SessionId),
    /// Oprește o comandă din fundal.
    StopProcess {
        session: SessionId,
        process: ProcessId,
    },
    /// Citește un fișier din workspace-ul sesiunii, pentru previzualizare.
    ReadFile {
        session: SessionId,
        path: String,
    },
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum ServerEvent {
    Sessions(Vec<SessionSummary>),
    Models(Vec<ModelInfo>),
    SessionCreated(SessionSummary),
    SessionOpened {
        summary: SessionSummary,
        messages: Vec<Message>,
        details: SessionDetails,
    },
    /// Un mesaj nou (al utilizatorului, confirmat, sau începutul unui răspuns).
    MessageStarted {
        session: SessionId,
        message: Message,
    },
    /// Un bloc nou la finalul mesajului.
    BlockAdded {
        session: SessionId,
        message: MessageId,
        block: Block,
    },
    /// Text adăugat la ultimul bloc de text al mesajului.
    TextDelta {
        session: SessionId,
        message: MessageId,
        text: String,
    },
    /// Un bloc schimbat (de ex. o comandă care s-a terminat sau un pas bifat).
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
    /// O comandă din fundal a pornit, a scris ceva sau s-a oprit (o înlocuiește pe cea cu același id).
    ProcessUpdated {
        session: SessionId,
        process: Process,
    },
    /// Răspunsul la [`ClientRequest::ReadFile`].
    FileRead {
        session: SessionId,
        file: FileView,
    },
    Error {
        session: Option<SessionId>,
        message: String,
    },
}
