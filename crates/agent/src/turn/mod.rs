mod connect;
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

use common::{AskAbout, AskReply, Limit, ToolCall};

use crate::context::Window;
use crate::provider::{Call, ChatMessage, Failure, Provider, Usage};
use crate::subagent::{Dispatch, Errand, Helper};
use crate::tools::{SPAWN_AGENT, Toolbox};
use crate::turn::connect::connect;
use crate::turn::guard::Guard;
pub use crate::turn::listen::Words;
use crate::turn::listen::listen;
pub use crate::turn::patience::Pace;
use crate::turn::patience::Patience;
pub(crate) use crate::turn::patience::agents_at_once;
pub(crate) use crate::turn::step::Done;
use crate::turn::summarize::summarize;
pub use crate::turn::task::{Model, Task};

const MOST_STEPS: usize = 50;

#[derive(Debug, Clone, PartialEq)]
pub enum Progress {
    Thinking,
    Limits(Vec<Limit>),
    Used(Usage),
    Text(String),
    StartedOver,
    Offline,
    LimitReached(Duration),
    Said(ChatMessage),
    Completed(ChatMessage),
    Tasks(Vec<common::Task>),
    ToolStarted(ToolCall),
    ToolChanged(ToolCall),
}

pub trait Host: Sync {
    type Helper: Helper;

    fn report(&self, progress: Progress);
    fn ask(&self, about: AskAbout) -> impl Future<Output = AskReply> + Send;
    fn helper(&self, errand: &Errand) -> impl Future<Output = Result<Self::Helper, String>> + Send;
    fn words(&self) -> impl Future<Output = Option<Words>> + Send;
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
    let mut history = task.history.clone();
    if let Some(tools) = tools {
        connect(tools, &mut history, host).await;
    }
    let specs_now = || tools.map(Toolbox::specs).unwrap_or_default();
    let mut specs = specs_now();
    let budget = task.model.budget;
    let mut window = Window::new(history, budget, &specs);
    let mut patience = Patience::new(pace, task.model.tokens_per_minute);
    let mut guard = Guard::default();
    let mut outcome = Outcome::default();
    let mut may_summarize = true;
    let mut steps = 0;
    while steps < MOST_STEPS {
        steps += 1;
        if listen(task, &mut window, host).await {
            steps = 1;
            guard = Guard::default();
        }
        let now = specs_now();
        if now != specs {
            window.set_tools(&now);
            specs = now;
        }
        if let Some(parting) = window.parting().filter(|_| may_summarize) {
            let done = summarize(provider, task, &mut patience, &mut window, parting, host).await;
            may_summarize = done == Ok(true);
        }
        let answer = patience
            .ask(provider, task, &specs, &mut window, host)
            .await?;
        if let Some(usage) = answer.usage {
            outcome.context = Some(usage.total());
            host.report(Progress::Used(usage));
        }
        let silent = answer.content.trim().is_empty();
        let calls = answer.calls;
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
                None => vec![step::take(&group[0], tools, budget, host).await],
            };
            for (call, done) in group.iter().zip(results) {
                understood |= done.understood;
                let message = ChatMessage::Tool {
                    call: call.id.clone(),
                    content: done.content,
                    failed: done.failed,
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
    let specs = task.tools.as_ref().map(Toolbox::specs).unwrap_or_default();
    let mut window = Window::new(task.history.clone(), task.model.budget, &specs);
    let mut patience = Patience::new(pace, task.model.tokens_per_minute);
    let all = window.all();
    let done = summarize(provider, task, &mut patience, &mut window, all, host).await?;
    Ok(Outcome {
        context: done.then(|| window.tokens()),
        halt: (!done).then_some(Halt::SaidNothing),
        ..Outcome::default()
    })
}
