use common::{AskAbout, AskReply, ToolKind, ToolOutput, ToolStatus};

use crate::context::{Parting, Window, notes};
use crate::provider::{Failure, Provider};
use crate::subagent::Errand;
use crate::turn::patience::Patience;
use crate::turn::step::card::Card;
use crate::turn::{Host, Progress, Task, Words};

const WHAT: &str = "what was said before";

struct Quietly<'a, H>(&'a H);

impl<H: Host> Host for Quietly<'_, H> {
    type Helper = H::Helper;

    fn report(&self, progress: Progress) {
        if !matches!(progress, Progress::Text(_) | Progress::StartedOver) {
            self.0.report(progress);
        }
    }

    async fn ask(&self, about: AskAbout) -> AskReply {
        self.0.ask(about).await
    }

    async fn helper(&self, errand: &Errand) -> Result<Self::Helper, String> {
        self.0.helper(errand).await
    }

    async fn words(&self) -> Option<Words> {
        self.0.words().await
    }
}

pub(super) async fn summarize<H: Host>(
    provider: &Provider,
    task: &Task,
    patience: &mut Patience,
    window: &mut Window,
    parting: Parting,
    host: &H,
) -> Result<bool, Failure> {
    let mut card = Card::new(ToolKind::Summary, WHAT.into(), host);
    card.show(ToolStatus::Running);
    let budget = task.model.budget;
    let request = notes::request(&parting.old, budget).to_vec();
    let mut question = Window::new(request, budget, &[]);
    let answer = patience
        .ask(provider, task, &[], &mut question, &Quietly(host))
        .await;
    let written = answer.map(|answer| {
        if let Some(usage) = answer.usage {
            host.report(Progress::Used(usage));
        }
        notes::read(&answer.content, budget)
    });
    let Ok(Some(written)) = written else {
        card.give_up("Not done");
        return written.map(|_| false);
    };
    for message in window.replace(parting, notes::summary(&written)) {
        host.report(Progress::Said(message));
    }
    card.show_with(ToolStatus::Passed, ToolOutput::Markdown(written));
    Ok(true)
}
