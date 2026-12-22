pub(super) mod card;
mod change;
mod command;
mod look;
mod plan;
mod talk;

use tokio::task::spawn_blocking;

use crate::context::Budget;
use crate::provider::Call;
use crate::tools::{Action, Toolbox, most_bytes};
use crate::turn::{Host, Progress};

pub struct Done {
    pub content: String,
    pub failed: bool,
    pub understood: bool,
}

impl Done {
    fn well(content: impl Into<String>) -> Self {
        Self {
            content: content.into(),
            failed: false,
            understood: true,
        }
    }

    fn badly(content: impl Into<String>) -> Self {
        Self {
            content: content.into(),
            failed: true,
            understood: true,
        }
    }

    fn unclear(content: impl Into<String>) -> Self {
        Self {
            content: content.into(),
            failed: true,
            understood: false,
        }
    }
}

struct Desk<'a, H> {
    tools: &'a Toolbox,
    most_bytes: usize,
    host: &'a H,
}

pub async fn take(call: &Call, tools: Option<&Toolbox>, budget: Budget, host: &impl Host) -> Done {
    let Some(tools) = tools else {
        return Done::unclear("There are no tools in this conversation.");
    };
    let desk = Desk {
        tools,
        most_bytes: most_bytes(budget.most),
        host,
    };
    match Action::read(call) {
        Err(why) => Done::unclear(why),
        Ok(Action::Look(look)) => desk.look(look).await,
        Ok(Action::Change(change)) => desk.change(change).await,
        Ok(Action::Run(command)) => desk.run(command).await,
        Ok(Action::Check(check)) => desk.check(&check).await,
        Ok(Action::Ask(question)) => desk.ask(question).await,
        Ok(Action::Propose(plan)) => desk.propose(plan).await,
        Ok(Action::Skill(wanted)) => desk.start_skill(&wanted),
        Ok(Action::Tasks(tasks)) => {
            host.report(Progress::Tasks(tasks));
            Done::well("The user sees the list.")
        }
    }
}

async fn apart<T: Send + 'static>(
    work: impl FnOnce() -> Result<T, String> + Send + 'static,
) -> Result<T, String> {
    let done = spawn_blocking(work).await;
    done.unwrap_or_else(|_| Err("Something went wrong inside the tool.".into()))
}
