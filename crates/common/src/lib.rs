//! Tipurile comune folosite la comunicarea dintre frontend-uri
//! (`rust-code-gui`, `rust-code-cui`) și `service`.
//!
//! Aici stau structurile pe care ambele părți trebuie să le înțeleagă la fel:
//! sesiuni, mesaje, modele și protocolul de cereri / evenimente.
//! Toate sunt `serde`, ca să poată trece prin orice transport (IPC, socket, fișier).

pub mod file;
pub mod ids;
pub mod message;
pub mod model;
pub mod process;
pub mod protocol;
pub mod session;

pub use file::FileView;
pub use ids::{MessageId, SessionId};
pub use message::{
    Block, DiffLine, DiffLineKind, Message, Role, Task, TaskState, ToolCall, ToolKind, ToolOutput,
    ToolStatus,
};
pub use model::{ModelInfo, PermissionMode, ProviderKind};
pub use process::{Process, ProcessId, ProcessStatus};
pub use protocol::{ClientRequest, ServerEvent};
pub use session::{Activity, FileChange, SessionDetails, SessionKind, SessionSummary, Workspace};
