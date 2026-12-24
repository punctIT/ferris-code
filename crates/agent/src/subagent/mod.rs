mod crew;
mod dispatch;
mod own;
mod post;
mod report;
mod team;

use std::future::Future;
use std::sync::Arc;

use common::SubagentKind;

use crate::project::files::Seen;
use crate::provider::{ChatMessage, Failure};
use crate::turn::{Host, Model, Outcome};

pub use crate::tools::Errand;
pub use crew::Crew;
pub(crate) use dispatch::Dispatch;
pub use own::{OwnAgent, OwnAgents};
pub(crate) use post::Mailbox;
pub(crate) use team::Team;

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
