mod crew;
mod dispatch;
mod own;
mod report;

use std::future::Future;

use crate::provider::Failure;
use crate::turn::{Host, Model, Outcome};

pub use crate::tools::Errand;
pub use crew::Crew;
pub(crate) use dispatch::Dispatch;
pub use own::{OwnAgent, OwnAgents};

pub trait Helper: Host + Send {
    fn model(&self) -> Option<&Model>;
    fn begins(&self);
    fn stopped(&self) -> impl Future<Output = ()> + Send;
    fn finished(&self, result: Result<Outcome, Failure>);
}
