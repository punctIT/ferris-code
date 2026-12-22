use std::collections::HashMap;
use std::time::{Duration, Instant};

use common::{
    Block, Message, MessageId, ProcessId, ProviderInfo, ProviderKind, ProviderStatus, ServerEvent,
    SessionDetails, SessionId, SessionSummary,
};

use crate::mock::script;

pub struct MockSession {
    pub summary: SessionSummary,
    pub messages: Vec<Message>,
    pub details: SessionDetails,
    pub on_open: Option<script::Script>,
}

pub struct World {
    pub sessions: Vec<MockSession>,
    pub models: Vec<common::ModelInfo>,
    pub providers: Vec<ProviderInfo>,
    pub next_id: u64,
    started: HashMap<ProcessId, Instant>,
}

impl World {
    pub fn new(
        sessions: Vec<MockSession>,
        models: Vec<common::ModelInfo>,
        providers: Vec<ProviderInfo>,
        next_id: u64,
    ) -> Self {
        let now = Instant::now();
        let started = sessions
            .iter()
            .flat_map(|s| &s.details.processes)
            .filter(|p| p.status.is_running())
            .map(|p| (p.id, now - Duration::from_secs(p.elapsed_secs)))
            .collect();
        let mut world = Self {
            sessions,
            models,
            providers,
            next_id,
            started,
        };
        world.sync_models();
        world
    }

    pub(super) fn provider_mut(&mut self, kind: ProviderKind) -> Option<&mut ProviderInfo> {
        self.providers.iter_mut().find(|p| p.kind == kind)
    }

    pub(super) fn sync_models(&mut self) {
        for m in &mut self.models {
            let Some(p) = self.providers.iter().find(|p| p.kind == m.provider) else {
                continue;
            };
            m.available = p.is_connected();
            m.note = match (&p.status, p.enabled) {
                (_, false) => Some("Disabled".into()),
                (ProviderStatus::Connected { .. }, true) => None,
                (ProviderStatus::Checking, true) => Some("Checking…".into()),
                (ProviderStatus::NotConfigured, true) => Some("No API key".into()),
                (ProviderStatus::Failed(_), true) if p.kind == ProviderKind::Local => {
                    Some("Not running".into())
                }
                (ProviderStatus::Failed(_), true) => Some("Key rejected".into()),
            };
        }
    }

    pub(super) fn models_of(&self, kind: ProviderKind) -> u32 {
        self.models.iter().filter(|m| m.provider == kind).count() as u32
    }

    pub(super) fn details(&self, id: SessionId) -> Option<SessionDetails> {
        let mut details = self
            .sessions
            .iter()
            .find(|s| s.summary.id == id)?
            .details
            .clone();
        let connected = self.providers.iter().filter(|p| p.is_connected());
        details.providers_connected = connected.count() as u32;
        for p in &mut details.processes {
            if let Some(t) = self.started.get(&p.id) {
                p.elapsed_secs = t.elapsed().as_secs();
            }
        }
        Some(details)
    }

    pub fn alloc(&mut self) -> u64 {
        self.next_id += 1;
        self.next_id
    }

    pub(super) fn session_mut(&mut self, id: SessionId) -> Option<&mut MockSession> {
        self.sessions.iter_mut().find(|s| s.summary.id == id)
    }

    pub(super) fn record(&mut self, ev: &ServerEvent) {
        match ev {
            ServerEvent::Providers(list) => self.providers.clone_from(list),
            ServerEvent::Models(list) => self.models.clone_from(list),
            ServerEvent::MessageStarted { session, message } => {
                if let Some(s) = self.session_mut(*session) {
                    s.messages.push(message.clone());
                }
            }
            ServerEvent::BlockAdded {
                session,
                message,
                block,
            } => {
                if let Some(m) = self.message_mut(*session, *message) {
                    m.blocks.push(block.clone());
                }
            }
            ServerEvent::TextDelta {
                session,
                message,
                text,
            } => {
                if let Some(m) = self.message_mut(*session, *message) {
                    match m.blocks.last_mut() {
                        Some(Block::Text(t)) => t.push_str(text),
                        _ => m.blocks.push(Block::Text(text.clone())),
                    }
                }
            }
            ServerEvent::BlockUpdated {
                session,
                message,
                index,
                block,
            } => {
                if let Some(slot) = self
                    .message_mut(*session, *message)
                    .and_then(|m| m.blocks.get_mut(*index))
                {
                    *slot = block.clone();
                }
            }
            ServerEvent::ActivityChanged { session, activity } => {
                if let Some(s) = self.session_mut(*session) {
                    s.summary.activity = *activity;
                }
            }
            ServerEvent::DetailsChanged { session, details } => {
                if let Some(s) = self.session_mut(*session) {
                    s.details = details.clone();
                }
            }
            ServerEvent::ProcessUpdated { session, process } => {
                if process.status.is_running() {
                    let start = Instant::now() - Duration::from_secs(process.elapsed_secs);
                    self.started.entry(process.id).or_insert(start);
                } else {
                    self.started.remove(&process.id);
                }
                if let Some(s) = self.session_mut(*session) {
                    let list = &mut s.details.processes;
                    match list.iter_mut().find(|p| p.id == process.id) {
                        Some(slot) => *slot = process.clone(),
                        None => list.insert(0, process.clone()),
                    }
                }
            }
            _ => {}
        }
    }

    fn message_mut(&mut self, session: SessionId, id: MessageId) -> Option<&mut Message> {
        self.session_mut(session)?
            .messages
            .iter_mut()
            .find(|m| m.id == id)
    }
}
