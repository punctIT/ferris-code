mod commands;
mod extensions;
mod files;
pub(super) mod tool_card;
mod user;
mod web;

pub(super) use commands::tell_the_end;
use common::Picture;
use tokio::task::spawn_blocking;

use crate::context::Budget;
use crate::provider::Call;
use crate::tools::{Action, Toolbox, most_bytes};
use crate::turn::{Host, Progress};

#[derive(Clone)]
pub struct Done {
    pub content: String,
    pub failed: bool,
    pub understood: bool,
    pub refused: bool,
    pub pictures: Vec<Picture>,
}

impl Done {
    pub(crate) fn well(content: impl Into<String>) -> Self {
        Self {
            content: content.into(),
            failed: false,
            understood: true,
            refused: false,
            pictures: Vec::new(),
        }
    }

    pub(crate) fn badly(content: impl Into<String>) -> Self {
        Self {
            content: content.into(),
            failed: true,
            understood: true,
            refused: false,
            pictures: Vec::new(),
        }
    }

    pub(crate) fn unclear(content: impl Into<String>) -> Self {
        Self {
            content: content.into(),
            failed: true,
            understood: false,
            refused: false,
            pictures: Vec::new(),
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
    match tools.read(call) {
        Err(why) => Done::unclear(why),
        Ok(Action::Look(look)) => desk.look(look).await,
        Ok(Action::OpenPage(wanted)) => desk.open_page(&wanted).await,
        Ok(Action::SearchWeb(wanted)) => desk.search_web(&wanted).await,
        Ok(Action::ShowPage(wanted)) => desk.show_page(&wanted).await,
        Ok(Action::SeePage(wanted)) => desk.see_page(&wanted).await,
        Ok(Action::UsePage(deed)) => desk.use_page(deed).await,
        Ok(Action::Change(change)) => desk.change(change).await,
        Ok(Action::Run(command)) => desk.run(command).await,
        Ok(Action::Check(check)) => desk.check(&check).await,
        Ok(Action::Ask(question)) => desk.ask(question).await,
        Ok(Action::Propose(plan)) => desk.propose(plan).await,
        Ok(Action::Skill(wanted)) => desk.start_skill(&wanted),
        Ok(Action::Tell(message)) => desk.write_to_agent(&message),
        Ok(Action::FindServed(wanted)) => desk.find_served(&wanted.words),
        Ok(Action::UseServed(tool, input)) => desk.use_served(&tool, &input).await,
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
