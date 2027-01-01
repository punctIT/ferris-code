pub(super) mod archive;
mod history;
mod pages;
mod run;
#[cfg(test)]
mod tests;
pub(super) mod wording;

pub use history::answer_every_call;
pub use run::{Answered, Line, Look, Looked, Run, RunsOn};

use std::time::Instant;

use agent::tools::Kit;
use common::{
    Activity, Block, BusyFor, ChangedBy, HowToAnswer, MessageId, SessionDetails, SessionId,
    SessionSummary, Subagent, TeamSoFar, TeamTask, WaitingMessage,
};

use crate::sessions::session::archive::{Header, Talk};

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
}
