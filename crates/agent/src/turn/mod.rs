mod guard;
mod patience;
mod step;
mod summarize;

#[cfg(test)]
mod tests;

use std::future::Future;
use std::time::Duration;

use common::{AskAbout, AskReply, Limit, ToolCall};

use crate::context::{Budget, Window};
use crate::provider::{ChatMessage, Endpoint, Failure, Provider, Question, ToolSpec, Usage};
use crate::tools::Toolbox;
use crate::turn::guard::Guard;
pub use crate::turn::patience::Pace;
use crate::turn::patience::Patience;
use crate::turn::summarize::summarize;

const MOST_STEPS: usize = 50;

#[derive(Debug, Clone)]
pub struct Task {
    pub endpoint: Endpoint,
    pub model: String,
    pub history: Vec<ChatMessage>,
    pub budget: Budget,
    pub longest_answer: Option<u32>,
    pub thinking: Option<bool>,
    pub tools: Option<Toolbox>,
}

impl Task {
    fn question<'a>(&'a self, window: &'a Window, tools: &'a [ToolSpec]) -> Question<'a> {
        Question {
            model: &self.model,
            messages: window.messages(),
            tools,
            longest_answer: self.longest_answer,
            thinking: self.thinking,
        }
    }
}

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
    Tasks(Vec<common::Task>),
    ToolStarted(ToolCall),
    ToolChanged(ToolCall),
}

pub trait Host: Sync {
    fn report(&self, progress: Progress);
    fn ask(&self, about: AskAbout) -> impl Future<Output = AskReply> + Send;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Outcome {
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
    let specs_now = || tools.map(Toolbox::specs).unwrap_or_default();
    let mut specs = specs_now();
    let mut window = Window::new(task.history.clone(), task.budget, &specs);
    let mut patience = Patience::new(pace);
    let mut guard = Guard::default();
    let mut outcome = Outcome::default();
    let mut may_summarize = true;
    for _ in 0..MOST_STEPS {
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
        for call in &calls {
            let done = step::take(call, tools, task.budget, host).await;
            understood |= done.understood;
            let message = ChatMessage::Tool {
                call: call.id.clone(),
                content: done.content,
                failed: done.failed,
            };
            window.push(message.clone());
            host.report(Progress::Said(message));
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
    let mut window = Window::new(task.history.clone(), task.budget, &specs);
    let mut patience = Patience::new(pace);
    let all = window.all();
    let done = summarize(provider, task, &mut patience, &mut window, all, host).await?;
    Ok(Outcome {
        context: done.then(|| window.tokens()),
        halt: (!done).then_some(Halt::SaidNothing),
    })
}
