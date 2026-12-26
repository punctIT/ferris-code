pub(super) mod archive;
mod pages;
pub(super) mod wording;

use std::sync::Arc;
use std::time::Instant;

use agent::provider::ChatMessage;
use agent::tools::Kit;
use common::{
    Activity, Ask, Block, BusyFor, ChangedBy, HowToAnswer, Message, MessageId, PageSeen,
    ProviderKind, Role, SessionDetails, SessionId, SessionSummary, Subagent, TeamSoFar, TeamTask,
    WaitingMessage,
};
use tokio::sync::mpsc::{UnboundedReceiver, UnboundedSender, unbounded_channel};
use tokio::sync::{Notify, oneshot, watch};
use tokio::task::AbortHandle;

use crate::sessions::hub::Job;
use crate::sessions::session::archive::{Header, Talk};

pub type Answered = oneshot::Sender<common::AskReply>;
pub type Looked = oneshot::Sender<Result<PageSeen, String>>;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Line {
    pub anyone_waits: bool,
    pub is_urgent: bool,
}

pub struct RunsOn {
    pub provider: ProviderKind,
    pub model: String,
    pub most_tokens: u32,
    pub how: HowToAnswer,
}

pub struct Run {
    pub number: u64,
    pub job: Job,
    pub provider: ProviderKind,
    pub model: String,
    pub most_tokens: u32,
    pub how: HowToAnswer,
    pub message: Option<MessageId>,
    pub history: Vec<ChatMessage>,
    pub unsaid: String,
    pub settled: usize,
    pub tool: Option<usize>,
    pub asks: Vec<(Ask, Answered)>,
    pub look: Option<Looked>,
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
            most_tokens: runs_on.most_tokens,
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

pub struct Waiting {
    pub message: WaitingMessage,
    pub how: HowToAnswer,
    pub is_noted: bool,
}

pub struct Session {
    pub summary: SessionSummary,
    pub talk: Option<Talk>,
    pub run: Option<Run>,
    pub waiting: Vec<Waiting>,
    pub kit: Kit,
    pub has_kit: bool,
    pub is_only_here: bool,
    pub rest_at: Option<Instant>,
    busy_since: Option<Instant>,
    activity_since: Instant,
}

impl Session {
    pub fn new(id: SessionId, header: Header, talk: Option<Talk>) -> Self {
        Self {
            summary: SessionSummary {
                id,
                kind: header.kind,
                title: header.title,
                pinned: header.pinned,
                activity: Activity::Idle,
                workspace: header.workspace,
                parent: header.parent,
                aside: header.aside,
                choice: header.choice,
            },
            has_kit: talk.is_some(),
            talk,
            run: None,
            waiting: Vec::new(),
            kit: Kit::default(),
            is_only_here: false,
            rest_at: None,
            busy_since: None,
            activity_since: Instant::now(),
        }
    }

    pub fn is_now(&mut self, activity: Activity) {
        let now = Instant::now();
        self.summary.activity = activity;
        self.activity_since = now;
        self.busy_since = activity.is_busy().then(|| self.busy_since.unwrap_or(now));
    }

    pub fn busy_for(&self) -> BusyFor {
        let seconds = |since: Instant| since.elapsed().as_secs().try_into().unwrap_or(u32::MAX);
        BusyFor {
            seconds: self.busy_since.map_or(0, seconds),
            in_this_activity: seconds(self.activity_since),
        }
    }

    pub fn header(&self) -> Header {
        let SessionSummary {
            kind,
            title,
            workspace,
            pinned,
            parent,
            aside,
            choice,
            ..
        } = self.summary.clone();
        let mut header = Header::new(kind, title, workspace);
        header.pinned = pinned;
        header.parent = parent;
        header.aside = aside;
        header.choice = choice;
        header
    }

    pub fn details(&self, providers_connected: u32) -> SessionDetails {
        SessionDetails {
            environment: "local".into(),
            providers_connected,
            context_used: self.talk.as_ref().map_or(0.0, |t| t.context_used),
            changes: self.kit.journal.changes(),
            changed_by: self.changed_by(),
            processes: self.kit.commands.list(),
            spent: self
                .talk
                .as_ref()
                .map_or_else(Vec::new, |t| t.spent.clone()),
        }
    }

    fn changed_by(&self) -> Vec<ChangedBy> {
        if self.summary.parent.is_some() {
            return Vec::new();
        }
        let turns = self.kit.journal.turns().into_iter();
        turns
            .map(|(turn, files)| ChangedBy {
                message: MessageId(turn),
                files,
            })
            .collect()
    }

    pub fn team(&self) -> TeamSoFar {
        let talk = self.talk.as_ref();
        talk.map_or_else(TeamSoFar::default, |talk| TeamSoFar {
            letters: talk.letters.clone(),
            tasks: talk.team_tasks.clone(),
        })
    }

    pub fn team_tasks(&self) -> &[TeamTask] {
        self.talk.as_ref().map_or(&[], |talk| &talk.team_tasks)
    }

    pub fn waiting(&self) -> Vec<WaitingMessage> {
        let line = self.waiting.iter();
        line.map(|waiting| waiting.message.clone()).collect()
    }

    pub fn line(&self) -> Line {
        Line {
            anyone_waits: !self.waiting.is_empty(),
            is_urgent: self.waiting.iter().any(|waiting| waiting.message.now),
        }
    }

    pub fn is_in_use(&self) -> bool {
        self.run.is_some() || !self.waiting.is_empty() || self.is_only_here
    }

    pub fn has_open_asks(&self) -> bool {
        self.run.as_ref().is_some_and(|run| !run.asks.is_empty())
    }

    pub fn card_of(&self, helper: SessionId) -> Option<(MessageId, usize, Subagent)> {
        let messages = self.talk.as_ref()?.messages.iter().rev();
        messages.into_iter().find_map(|(message, _)| {
            let blocks = message.blocks.iter().enumerate();
            blocks.rev().find_map(|(place, block)| match block {
                Block::Agent(agent) if agent.session == helper => {
                    Some((message.id, place, agent.clone()))
                }
                _ => None,
            })
        })
    }

    pub fn history(&self) -> Vec<ChatMessage> {
        let talk = self.talk.iter().flat_map(|t| &t.messages);
        talk.flat_map(|(_, history)| history.clone()).collect()
    }

    pub fn work_so_far(&self) -> Vec<ChatMessage> {
        let going_on = self.run.as_ref().and_then(|run| run.message);
        let talk = self.talk.iter().flat_map(|t| &t.messages);
        let said = talk.filter(|(message, _)| Some(message.id) != going_on);
        let mut work: Vec<_> = said.flat_map(|(_, history)| history.clone()).collect();
        if let Some(run) = &self.run {
            let mut now = run.history.clone();
            answer_every_call(&mut now, wording::STILL_GOING);
            work.extend(now);
        }
        work
    }

    pub fn has_more_than_a_summary(&self) -> bool {
        let talk = self.talk.iter().flat_map(|t| t.messages.iter().rev());
        let newest = talk.flat_map(|(_, history)| history.iter().rev()).next();
        newest.is_some_and(|m| !matches!(m, ChatMessage::Summary { .. }))
    }

    pub fn typed(&self) -> Option<String> {
        let (message, history) = self.talk.as_ref()?.messages.last()?;
        let text = message.plain_text();
        let untouched =
            matches!(&history[..], [ChatMessage::User { content, .. }] if *content == text);
        (message.role == Role::User && untouched).then_some(text)
    }

    pub fn last_question(&self) -> Option<MessageId> {
        let messages = &self.talk.as_ref()?.messages;
        let mut asked = messages.iter().rev().filter(|(m, _)| m.role == Role::User);
        asked.next().map(|(message, _)| message.id)
    }

    pub fn next_message(&self) -> MessageId {
        let used = self.talk.iter().flat_map(|t| &t.messages);
        MessageId(used.map(|(m, _)| m.id.0).max().unwrap_or(0) + 1)
    }

    pub fn message_mut(&mut self, id: MessageId) -> Option<&mut (Message, Vec<ChatMessage>)> {
        let messages = &mut self.talk.as_mut()?.messages;
        messages.iter_mut().rev().find(|(m, _)| m.id == id)
    }

    pub fn answer_mut(&mut self) -> Option<&mut Message> {
        let message = self.run.as_ref()?.message?;
        self.message_mut(message).map(|(message, _)| message)
    }

    pub fn last_answer(&self) -> Option<MessageId> {
        let (last, _) = self.talk.as_ref()?.messages.last()?;
        (last.role == Role::Assistant).then_some(last.id)
    }

    pub fn unfinished(&mut self) -> Option<(Message, Vec<ChatMessage>)> {
        let last = self.last_answer()?;
        let (message, history) = self.message_mut(last)?;
        let is_kept = |m: &ChatMessage| {
            matches!(
                m,
                ChatMessage::Tool { .. } | ChatMessage::Summary { .. } | ChatMessage::Report { .. }
            )
        };
        let steps = history.iter().rposition(is_kept)?;
        let mut after = history.split_off(steps + 1);
        after.retain(|m| matches!(m, ChatMessage::User { .. }));
        history.append(&mut after);
        let words = |block: &Block| {
            matches!(
                block,
                Block::Text(_) | Block::Thoughts(_) | Block::Notice(_)
            )
        };
        while message.blocks.last().is_some_and(words) {
            message.blocks.pop();
        }
        Some((message.clone(), history.clone()))
    }
}

pub fn answer_every_call(history: &mut Vec<ChatMessage>, how: &str) {
    let Some(last) = history.iter().rposition(|m| !m.calls().is_empty()) else {
        return;
    };
    let answered: Vec<String> = history[last..]
        .iter()
        .filter_map(|message| match message {
            ChatMessage::Tool { call, .. } => Some(call.clone()),
            _ => None,
        })
        .collect();
    let calls = history[last].calls().iter();
    let missing: Vec<ChatMessage> = calls
        .filter(|call| !answered.contains(&call.id))
        .map(|call| ChatMessage::Tool {
            call: call.id.clone(),
            content: how.into(),
            failed: true,
            pictures: Vec::new(),
        })
        .collect();
    let end = last + 1 + answered.len();
    history.splice(end..end, missing);
}

#[cfg(test)]
mod tests {
    use super::*;
    use agent::provider::Call;

    #[test]
    fn no_call_is_left_without_a_result() {
        let call = |id: &str| Call {
            id: id.into(),
            name: "search".into(),
            arguments: "{}".into(),
        };
        let result = |id: &str| ChatMessage::Tool {
            call: id.into(),
            content: "found".into(),
            failed: false,
            pictures: Vec::new(),
        };
        let step = |ids: &[&str]| ChatMessage::Assistant {
            content: String::new(),
            calls: ids.iter().map(|id| call(id)).collect(),
            original: None,
        };
        let mut history = vec![step(&["a"]), result("a"), step(&["b", "c"]), result("b")];
        answer_every_call(&mut history, wording::STOPPED);
        assert_eq!(history.len(), 5);
        assert!(matches!(&history[4], ChatMessage::Tool { call, failed: true, .. } if call == "c"));
        let whole = history.clone();
        answer_every_call(&mut history, wording::STOPPED);
        assert_eq!(history, whole);
    }
}
