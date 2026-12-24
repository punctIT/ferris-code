mod board;
mod crew;
mod dispatch;
mod own;
mod post;
mod report;
mod sharing;
mod team;
mod wanted;

use std::future::Future;
use std::sync::Arc;

use common::SubagentKind;

use crate::project::files::Seen;
use crate::provider::{ChatMessage, Failure};
use crate::turn::{Host, Model, Outcome};

pub use crate::tools::Errand;
pub(crate) use board::NewTask;
pub use board::words::left_over;
pub use crew::Crew;
pub(crate) use dispatch::Dispatch;
pub use own::{OwnAgent, OwnAgents, describes_an_agent};
pub(crate) use post::{Mailbox, Next};
pub(crate) use report::report;
pub(crate) use team::Team;
pub(crate) use wanted::asks_for_agents;

pub trait Helper: Host + Send {
    fn model(&self) -> Option<&Model>;
    fn seen(&self) -> Arc<Seen>;
    fn begins(&self);
    fn stopped(&self) -> impl Future<Output = ()> + Send;
    fn finished(&self, result: Result<Outcome, Failure>);
}

pub struct Former<T> {
    pub helper: T,
    pub kind: SubagentKind,
    pub history: Vec<ChatMessage>,
}
