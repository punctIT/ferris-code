mod agent_loop;
mod model_calls;
mod step;
mod task;
#[cfg(test)]
mod tests;

use std::future::Future;
use std::time::Duration;

use common::{
    AskAbout, AskReply, Letter, Limit, PageSeen, PageWish, Picture, TeamChange, ToolCall,
};
use tokio::select;

use crate::context::Window;
use crate::provider::{ChatMessage, Failure, Provider, Usage};
use crate::subagent::{Dispatch, Errand, Former, Helper, Team};
use crate::turn::agent_loop::Lead;
pub use crate::turn::agent_loop::Words;
pub use crate::turn::model_calls::draw_picture::{Painter, draw};
pub use crate::turn::model_calls::retry::Pace;
use crate::turn::model_calls::retry::Patience;
use crate::turn::model_calls::summarize::summarize;
pub(crate) use crate::turn::step::Done;
pub use crate::turn::task::{Model, Task};

pub const MOST_STEPS: usize = 150;

#[derive(Debug, Clone, PartialEq)]
pub enum Progress {
    Thinking,
    Waiting,
    Asleep,
    Limits(Vec<Limit>),
    Used(Usage),
    Filled(f32),
    WindowIs(u32),
    Thought(String),
    Text(String),
    StartedOver,
    Offline,
    LimitReached(Duration),
    Said(ChatMessage),
    Completed(ChatMessage),
    Wrote(Letter),
    Read(Letter),
    Shared(TeamChange),
    NotReused(String),
    Tasks(Vec<common::Task>),
    Picture(Picture),
    ToolStarted(ToolCall),
    ToolChanged(ToolCall),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Attention {
    Free,
    Busy,
}

pub trait Host: Sync {
    type Helper: Helper;

    fn report(&self, progress: Progress);
    fn ask(&self, about: AskAbout) -> impl Future<Output = AskReply> + Send;
    fn helper(&self, errand: &Errand) -> impl Future<Output = Result<Self::Helper, String>> + Send;
    fn call_back(
        &self,
        title: &str,
    ) -> impl Future<Output = Result<Former<Self::Helper>, String>> + Send;
    fn wanted(&self) -> impl Future<Output = String> + Send;
    fn words(&self) -> impl Future<Output = Option<Words>> + Send;
    fn called(&self, attention: Attention) -> impl Future<Output = ()> + Send;
    fn page(&self, wish: PageWish) -> impl Future<Output = Result<PageSeen, String>> + Send;
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Outcome {
    pub said: String,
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
    together(provider, task, pace, host, None).await
}

pub async fn assist<H: Host>(
    provider: &Provider,
    task: &Task,
    pace: Pace,
    host: &H,
) -> Result<Outcome, Failure> {
    let wanted = host.wanted().await;
    together(provider, task, pace, host, Some(&wanted)).await
}

async fn together<H: Host>(
    provider: &Provider,
    task: &Task,
    pace: Pace,
    host: &H,
    wanted: Option<&str>,
) -> Result<Outcome, Failure> {
    let dispatch = Dispatch::of(provider, task, pace, host);
    let (team, office) = Team::led_by(host, dispatch.as_ref(), task.model.budget);
    let lead = async {
        let lead = Lead::begin(provider, task, pace, host, team).await;
        match wanted {
            Some(title) => lead.assist(title).await,
            None => lead.work().await,
        }
    };
    select! {
        biased;
        ended = lead => ended,
        never = office.stay_open() => match never {},
    }
}

pub async fn compact<H: Host>(
    provider: &Provider,
    task: &Task,
    pace: Pace,
    host: &H,
) -> Result<Outcome, Failure> {
    let specs = task.specs();
    let mut window = Window::new(task.talk(), task.model.budget, &specs);
    let mut patience = Patience::new(pace);
    let all = window.all();
    let done = summarize(provider, task, &mut patience, &mut window, all, host).await?;
    let is_done = done.is_some();
    for message in done.into_iter().flatten() {
        host.report(Progress::Said(message));
    }
    host.report(Progress::Filled(window.filled()));
    Ok(Outcome {
        halt: (!is_done).then_some(Halt::SaidNothing),
        ..Outcome::default()
    })
}
