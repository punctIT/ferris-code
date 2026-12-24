mod connect;
mod draw;
mod guard;
mod listen;
mod patience;
mod step;
mod summarize;
mod task;

#[cfg(test)]
mod tests;

use std::future::Future;
use std::time::Duration;

use common::{AskAbout, AskReply, Limit, PageSeen, PageWish, Picture, ToolCall};

use crate::context::Window;
use crate::provider::{Call, ChatMessage, Failure, Provider, Usage};
use crate::subagent::{Dispatch, Errand, Helper};
use crate::tools::{MAKE_PICTURE, SPAWN_AGENT};
use crate::turn::connect::connect;
use crate::turn::draw::Easel;
pub use crate::turn::draw::{Painter, draw};
use crate::turn::guard::Guard;
pub use crate::turn::listen::Words;
use crate::turn::listen::listen;
pub use crate::turn::patience::Pace;
use crate::turn::patience::Patience;
pub(crate) use crate::turn::patience::agents_at_once;
pub(crate) use crate::turn::step::Done;
use crate::turn::summarize::summarize;
pub use crate::turn::task::{Model, Task};

pub const MOST_STEPS: usize = 150;

#[derive(Debug, Clone, PartialEq)]
pub enum Progress {
    Thinking,
    Limits(Vec<Limit>),
    Used(Usage),
    Thought(String),
    Text(String),
    StartedOver,
    Offline,
    LimitReached(Duration),
    Said(ChatMessage),
    Completed(ChatMessage),
    Tasks(Vec<common::Task>),
    Picture(Picture),
    ToolStarted(ToolCall),
    ToolChanged(ToolCall),
}

pub trait Host: Sync {
    type Helper: Helper;

    fn report(&self, progress: Progress);
    fn ask(&self, about: AskAbout) -> impl Future<Output = AskReply> + Send;
    fn helper(&self, errand: &Errand) -> impl Future<Output = Result<Self::Helper, String>> + Send;
    fn words(&self) -> impl Future<Output = Option<Words>> + Send;
    fn page(&self, wish: PageWish) -> impl Future<Output = Result<PageSeen, String>> + Send;
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Outcome {
    pub said: String,
    pub context: Option<u32>,
    pub halt: Option<Halt>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Halt {
    CutShort,
    SaidNothing,
    TooManySteps,
    Repeating,
    Confused,
}

pub async fn run<H: Host>(
    provider: &Provider,
    task: &Task,
    pace: Pace,
    host: &H,
) -> Result<Outcome, Failure> {
    let tools = task.tools.as_ref();
    let mut history = task.talk();
    if let Some(tools) = tools {
        connect(tools, &mut history, host).await;
    }
    let mut specs = task.specs();
    let budget = task.model.budget;
    let easel = task.painter.as_ref().map(|painter| Easel {
        provider,
        painter,
        album: &task.album,
        host,
    });
    let mut window = Window::new(history, budget, &specs);
    let mut patience = Patience::new(pace, task.model.tokens_per_minute);
    let mut guard = Guard::default();
    let mut outcome = Outcome::default();
    let mut may_summarize = true;
    let mut may_ask_again = true;
    let mut unproven = Vec::new();
    let mut steps = 0;
    while steps < MOST_STEPS {
        steps += 1;
        if listen(task, &mut window, host).await {
            steps = 1;
            guard = Guard::default();
        }
        let now = task.specs();
        if now != specs {
            window.set_tools(&now);
            specs = now;
        }
        if let Some(parting) = window.parting().filter(|_| may_summarize) {
            let done = summarize(provider, task, &mut patience, &mut window, parting, host).await;
            unproven = done.ok().flatten().unwrap_or_default();
            may_summarize = !unproven.is_empty();
        }
        let answer = patience
            .ask(provider, task, &specs, &mut window, host)
            .await?;
        for message in unproven.drain(..) {
            host.report(Progress::Said(message));
        }
        if let Some(usage) = answer.usage {
            window.learn(usage.sent);
            outcome.context = Some(usage.total());
            host.report(Progress::Used(usage));
        }
        let silent = answer.content.trim().is_empty();
        let calls = answer.calls;
        if silent && calls.is_empty() && !answer.cut_short && may_ask_again {
            may_ask_again = false;
            continue;
        }
        if !silent {
            outcome.said.clone_from(&answer.content);
        }
        if !silent || !calls.is_empty() {
            let message = ChatMessage::Assistant {
                content: answer.content,
                calls: calls.clone(),
                original: answer.original,
            };
            window.push(message.clone());
            host.report(Progress::Said(message));
        }
        if calls.is_empty() {
            outcome.halt = if answer.cut_short {
                Some(Halt::CutShort)
            } else {
                silent.then_some(Halt::SaidNothing)
            };
            return Ok(outcome);
        }
        let mut understood = false;
        let lead = tools.and_then(|tools| Some((tools, tools.crew()?)));
        let is_errand = |call: &Call| lead.is_some() && call.name == SPAWN_AGENT;
        for group in calls.chunk_by(|a, b| is_errand(a) && is_errand(b)) {
            let results = match lead.filter(|_| is_errand(&group[0])) {
                Some((tools, crew)) => {
                    let dispatch = Dispatch {
                        provider,
                        task,
                        tools,
                        crew,
                        pace,
                        host,
                    };
                    dispatch.send(group, patience.agents_at_once()).await
                }
                None => vec![
                    match easel.as_ref().filter(|_| group[0].name == MAKE_PICTURE) {
                        Some(easel) => {
                            let talk = window.messages();
                            easel.take(&group[0], talk, &mut patience).await
                        }
                        None => step::take(&group[0], tools, budget, host).await,
                    },
                ],
            };
            for (call, done) in group.iter().zip(results) {
                understood |= done.understood;
                let message = ChatMessage::Tool {
                    call: call.id.clone(),
                    content: done.content,
                    failed: done.failed,
                    pictures: done.pictures,
                };
                window.push(message.clone());
                host.report(Progress::Said(message));
            }
        }
        outcome.halt = guard.check(&calls, understood);
        if outcome.halt.is_some() {
            return Ok(outcome);
        }
    }
    outcome.halt = Some(Halt::TooManySteps);
    Ok(outcome)
}

pub async fn compact<H: Host>(
    provider: &Provider,
    task: &Task,
    pace: Pace,
    host: &H,
) -> Result<Outcome, Failure> {
    let specs = task.specs();
    let mut window = Window::new(task.talk(), task.model.budget, &specs);
    let mut patience = Patience::new(pace, task.model.tokens_per_minute);
    let all = window.all();
    let done = summarize(provider, task, &mut patience, &mut window, all, host).await?;
    let is_done = done.is_some();
    for message in done.into_iter().flatten() {
        host.report(Progress::Said(message));
    }
    Ok(Outcome {
        context: is_done.then(|| window.tokens()),
        halt: (!is_done).then_some(Halt::SaidNothing),
        ..Outcome::default()
    })
}
