mod crew;
mod post_office;
mod running;
mod shared_tasks;

use std::future::Future;
use std::sync::Arc;

use common::SubagentKind;

use crate::project::files::Seen;
use crate::provider::{ChatMessage, Failure};
use crate::turn::{Host, Model, Outcome};

pub use crate::tools::{Errand, OtherModels};
pub use crew::Crew;
pub(crate) use crew::asked_for::asks_for_agents;
pub use crew::own_agents::{OwnAgent, OwnAgents, describes_an_agent};
pub(crate) use post_office::{Mailbox, Next};
pub(crate) use running::dispatch::Dispatch;
pub(crate) use running::report::report;
pub(crate) use running::team::Team;
pub(crate) use shared_tasks::NewTask;
pub use shared_tasks::wording::left_over;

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
