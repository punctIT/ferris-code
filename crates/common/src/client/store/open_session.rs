use std::collections::HashMap;

use crate::client::store::PlanId;
use crate::client::store::earlier::EarlierPart;
use crate::{
    Activity, Ask, AskAbout, Block, BusyFor, Message, MessageId, Process, ProcessId, Role,
    ServerEvent, SessionDetails, SessionId, SessionSummary, Subagent, TeamSoFar, ToolCall,
    ToolKind, ToolOutput, ToolStatus, WaitingId, WaitingMessage,
};

pub struct Plan<'a> {
    pub id: PlanId,
    pub call: &'a ToolCall,
    pub text: &'a str,
}

pub struct OpenSession {
    pub summary: SessionSummary,
    pub messages: Vec<Message>,
    pub details: SessionDetails,
    pub asks: Vec<Ask>,
    pub waiting: Vec<WaitingMessage>,
    pub team: Box<TeamSoFar>,
    pub busy_since: Option<f64>,
    pub activity_since: f64,
    pub(super) earlier: EarlierPart,
    process_seen: HashMap<ProcessId, f64>,
}

impl OpenSession {
    pub(super) fn new(
        summary: SessionSummary,
        messages: Vec<Message>,
        details: SessionDetails,
        asks: Vec<Ask>,
        busy: BusyFor,
        now: f64,
    ) -> Self {
        let mut open = Self {
            busy_since: summary
                .activity
                .is_busy()
                .then_some(now - f64::from(busy.seconds)),
            summary,
            messages,
            details,
            asks,
            waiting: Vec::new(),
            team: Box::default(),
            activity_since: now - f64::from(busy.in_this_activity),
            earlier: EarlierPart::default(),
            process_seen: HashMap::new(),
        };
        open.saw_processes(now);
        open
    }

    pub fn waiting(&self, id: WaitingId) -> Option<&WaitingMessage> {
        self.waiting.iter().find(|message| message.id == id)
    }

    pub fn is_busy(&self) -> bool {
        self.summary.activity.is_busy()
    }

    pub fn elapsed(&self, p: &Process, now: f64) -> u64 {
        let extra = match (p.status.is_running(), self.process_seen.get(&p.id)) {
            (true, Some(seen)) => (now - seen).max(0.0) as u64,
            _ => 0,
        };
        p.elapsed_secs + extra
    }

    pub fn process(&self, id: ProcessId) -> Option<&Process> {
        self.details.processes.iter().find(|p| p.id == id)
    }

    pub fn agents(&self) -> Vec<&Subagent> {
        let blocks = self.all_cards().flat_map(|message| &message.blocks);
        let agents = blocks.filter_map(|block| match block {
            Block::Agent(agent) => Some(agent),
            _ => None,
        });
        let (over, mut agents): (Vec<_>, Vec<_>) = agents.partition(|agent| agent.state.is_over());
        agents.extend(over.into_iter().rev());
        agents
    }

    pub fn agent(&self, id: SessionId) -> Option<&Subagent> {
        self.agents().into_iter().find(|agent| agent.session == id)
    }

    pub fn plans(&self) -> Vec<Plan<'_>> {
        let mut plans = Vec::new();
        for message in self.all_cards().rev() {
            for (block, content) in message.blocks.iter().enumerate().rev() {
                if let Block::Tool(call) = content
                    && call.kind == ToolKind::Plan
                    && let ToolOutput::Markdown(text) = &call.output
                {
                    let message = message.id;
                    let id = PlanId { message, block };
                    plans.push(Plan { id, call, text });
                }
            }
        }
        plans
    }

    pub fn plan(&self, id: PlanId) -> Option<Plan<'_>> {
        self.plans().into_iter().find(|plan| plan.id == id)
    }

    pub(super) fn plan_to_approve(&self) -> Option<PlanId> {
        let asked = self.asks.iter().any(|ask| ask.about == AskAbout::Plan);
        let mut plans = self.plans().into_iter().filter(|_| asked);
        let waiting = plans.find(|plan| plan.call.status == ToolStatus::Waiting);
        waiting.map(|plan| plan.id)
    }

    pub fn seconds_to_wait(&self, now: f64) -> Option<u32> {
        let Activity::LimitReached { seconds } = self.summary.activity else {
            return None;
        };
        let passed = (now - self.activity_since).max(0.0) as u32;
        Some(seconds.saturating_sub(passed))
    }

    pub fn as_markdown(&self) -> String {
        let mut out = format!("# {}\n", self.summary.title);
        for message in &self.messages {
            let who = match message.role {
                Role::User => "You",
                Role::Assistant => "ferris-code",
            };
            let text = message.plain_text();
            if !text.is_empty() {
                out += &format!("\n## {who}\n\n{text}\n");
            }
        }
        out
    }

    pub(super) fn lose_service(&mut self, now: f64) {
        super::settle(&mut self.summary.activity);
        self.asks.clear();
        self.busy_since = None;
        let running = &self.details.processes;
        let elapsed: Vec<u64> = running.iter().map(|p| self.elapsed(p, now)).collect();
        for (p, secs) in self.details.processes.iter_mut().zip(elapsed) {
            p.elapsed_secs = secs;
        }
        self.process_seen.clear();
    }

    fn saw_processes(&mut self, now: f64) {
        self.process_seen = self.details.processes.iter().map(|p| (p.id, now)).collect();
    }

    fn message_mut(&mut self, id: MessageId) -> Option<&mut Message> {
        self.messages.iter_mut().rev().find(|m| m.id == id)
    }

    pub(super) fn is_now(&mut self, activity: Activity, now: f64) {
        let was_busy = self.is_busy();
        self.summary.activity = activity;
        self.activity_since = now;
        if !activity.is_busy() {
            self.busy_since = None;
        } else if !was_busy {
            self.busy_since = Some(now);
        }
    }

    pub(super) fn has_new_details(&mut self, details: SessionDetails, now: f64) -> bool {
        let files_changed = self.details.changes != details.changes;
        self.details = details;
        self.saw_processes(now);
        files_changed
    }

    pub(super) fn hear(&mut self, event: ServerEvent, now: f64) {
        match event {
            ServerEvent::MessageStarted { message, .. } => self.messages.push(message),
            ServerEvent::MessageChanged { message, .. } => {
                if let Some(known) = self.message_mut(message.id) {
                    *known = message;
                }
            }
            ServerEvent::MessageRemoved { message, .. } => {
                self.messages.retain(|m| m.id != message);
            }
            ServerEvent::BlockAdded { message, block, .. } => {
                if let Some(known) = self.message_mut(message) {
                    known.blocks.push(block);
                }
            }
            ServerEvent::BlockUpdated {
                message,
                index,
                block,
                ..
            } => {
                let known = match self.messages.first() {
                    Some(first) if message < first.id => self.card_mut(message),
                    _ => self.message_mut(message),
                };
                if let Some(slot) = known.and_then(|m| m.blocks.get_mut(index)) {
                    *slot = block;
                }
            }
            ServerEvent::TextDelta { message, text, .. } => {
                if let Some(known) = self.message_mut(message) {
                    match known.blocks.last_mut() {
                        Some(Block::Text(written)) => written.push_str(&text),
                        Some(Block::Thoughts(thoughts)) => thoughts.text.push_str(&text),
                        _ => known.blocks.push(Block::Text(text)),
                    }
                }
            }
            ServerEvent::AskOpened { ask, .. } => self.asks.push(ask),
            ServerEvent::AskClosed { ask, .. } => self.asks.retain(|known| known.id != ask),
            ServerEvent::WaitingChanged { waiting, .. } => self.waiting = waiting,
            ServerEvent::LetterWritten { letter, .. } => self.team.letters.push(letter),
            ServerEvent::TeamTasksChanged { change, .. } => change.apply(&mut self.team.tasks),
            ServerEvent::ProcessUpdated { process, .. } => {
                self.process_seen.insert(process.id, now);
                let list = &mut self.details.processes;
                match list.iter_mut().find(|p| p.id == process.id) {
                    Some(slot) => *slot = process,
                    None => list.insert(0, process),
                }
            }
            _ => {}
        }
    }
}
