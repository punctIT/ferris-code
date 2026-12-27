use common::{AskAbout, AskReply, PageSeen, PageWish, ToolKind, ToolOutput, ToolStatus};

use crate::context::{Parting, Window, summary};
use crate::provider::{ChatMessage, Failure, Provider};
use crate::subagent::{Errand, Former};
use crate::turn::model_calls::retry::Patience;
use crate::turn::step::tool_card::Card;
use crate::turn::{Attention, Host, Progress, Task, Words};

const WHAT: &str = "what was said before";

struct Quietly<'a, H>(&'a H);

impl<H: Host> Host for Quietly<'_, H> {
    type Helper = H::Helper;

    fn report(&self, progress: Progress) {
        let own = matches!(
            progress,
            Progress::Thought(_) | Progress::Text(_) | Progress::StartedOver
        );
        if !own {
            self.0.report(progress);
        }
    }

    async fn ask(&self, about: AskAbout) -> AskReply {
        self.0.ask(about).await
    }

    async fn helper(&self, errand: &Errand) -> Result<Self::Helper, String> {
        self.0.helper(errand).await
    }

    async fn call_back(&self, title: &str) -> Result<Former<Self::Helper>, String> {
        self.0.call_back(title).await
    }

    async fn wanted(&self) -> String {
        self.0.wanted().await
    }

    async fn words(&self) -> Option<Words> {
        self.0.words().await
    }

    async fn called(&self, attention: Attention) {
        self.0.called(attention).await;
    }

    async fn page(&self, wish: PageWish) -> Result<PageSeen, String> {
        self.0.page(wish).await
    }
}

pub(in crate::turn) async fn make_room<H: Host>(
    provider: &Provider,
    task: &Task,
    patience: &mut Patience,
    window: &mut Window,
    parting: Parting,
    host: &H,
) -> Result<Option<Vec<ChatMessage>>, Failure> {
    let budget = window.budget();
    let room = summary::room_for_a_log(budget);
    let Some(log) = summary::step_log(&parting.old, room) else {
        return summarize(provider, task, patience, window, parting, host).await;
    };
    let summary = summary::summary(&parting.words, &log, budget);
    let fresh = window.replace(parting, summary);
    let mut card = Card::new(ToolKind::Summary, WHAT.into(), host);
    card.show_with(ToolStatus::Passed, ToolOutput::Markdown(log));
    Ok(Some(fresh))
}

pub(in crate::turn) async fn summarize<H: Host>(
    provider: &Provider,
    task: &Task,
    patience: &mut Patience,
    window: &mut Window,
    parting: Parting,
    host: &H,
) -> Result<Option<Vec<ChatMessage>>, Failure> {
    let mut card = Card::new(ToolKind::Summary, WHAT.into(), host);
    card.show(ToolStatus::Running);
    let budget = window.budget();
    let request = summary::request(&parting.old, budget).to_vec();
    let mut question = Window::new(request, budget, &[]);
    let answer = patience
        .ask(provider, task, &[], &mut question, &Quietly(host))
        .await;
    let written = answer.map(|answer| {
        if let Some(usage) = answer.usage {
            host.report(Progress::Used(usage));
        }
        summary::read(&answer.content, budget)
    });
    let Ok(Some(written)) = written else {
        card.give_up("Not done");
        return written.map(|_| None);
    };
    let summary = summary::summary(&parting.words, &written, budget);
    let fresh = window.replace(parting, summary);
    card.show_with(ToolStatus::Passed, ToolOutput::Markdown(written));
    Ok(Some(fresh))
}
