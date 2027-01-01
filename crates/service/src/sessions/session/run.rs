use std::sync::Arc;
use std::time::Instant;

use agent::provider::ChatMessage;
use common::{Ask, HowToAnswer, MessageId, PageSeen, ProviderKind};
use tokio::sync::mpsc::{UnboundedReceiver, UnboundedSender, unbounded_channel};
use tokio::sync::{Notify, oneshot, watch};
use tokio::task::AbortHandle;

use crate::server::ClientId;
use crate::sessions::hub::Job;

pub type Answered = oneshot::Sender<common::AskReply>;

pub type Looked = oneshot::Sender<Result<PageSeen, String>>;

pub struct Look {
    pub tell: Looked,
    pub may_come_from: Vec<ClientId>,
}

impl Look {
    pub fn is_lost_without(&mut self, app: ClientId) -> bool {
        self.may_come_from.retain(|other| *other != app);
        self.may_come_from.is_empty()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Line {
    pub anyone_waits: bool,
    pub is_urgent: bool,
}

pub struct RunsOn {
    pub provider: ProviderKind,
    pub model: String,
    pub how: HowToAnswer,
}

pub struct Run {
    pub number: u64,
    pub job: Job,
    pub provider: ProviderKind,
    pub model: String,
    pub how: HowToAnswer,
    pub message: Option<MessageId>,
    pub history: Vec<ChatMessage>,
    pub unsaid: String,
    pub settled: usize,
    pub tool: Option<usize>,
    pub asks: Vec<(Ask, Answered)>,
    pub look: Option<Look>,
    pub line: watch::Sender<Line>,
    pub calls: UnboundedSender<String>,
    pub waits: bool,
    pub task: Option<AbortHandle>,
    pub stop: Arc<Notify>,
    pub began: Option<Instant>,
}

impl Run {
    pub fn new(
        number: u64,
        job: Job,
        runs_on: RunsOn,
        line: Line,
    ) -> (Self, UnboundedReceiver<String>) {
        let (calls, called) = unbounded_channel();
        let run = Self {
            number,
            job,
            provider: runs_on.provider,
            model: runs_on.model,
            how: runs_on.how,
            message: None,
            history: Vec::new(),
            unsaid: String::new(),
            settled: 0,
            tool: None,
            asks: Vec::new(),
            look: None,
            line: watch::Sender::new(line),
            calls,
            waits: false,
            task: None,
            stop: Arc::default(),
            began: None,
        };
        (run, called)
    }

    pub fn stop(&self) {
        if let Some(task) = &self.task {
            task.abort();
        }
        self.stop.notify_one();
    }
}
