use std::collections::{HashMap, VecDeque};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::thread;
use std::time::{Duration, Instant};

use common::{
    Activity, Block, ClientRequest, Message, MessageId, ProcessId, ProcessStatus, ProviderInfo,
    ProviderKind, ProviderStatus, ServerEvent, SessionDetails, SessionId, SessionKind,
    SessionSummary, key_hint,
};

use super::{Backend, Waker, mock_data, mock_script};

pub struct MockBackend {
    requests: Sender<ClientRequest>,
    events: Receiver<ServerEvent>,
}

impl MockBackend {
    pub fn spawn(wake: Waker) -> Self {
        let (req_tx, req_rx) = mpsc::channel();
        let (ev_tx, ev_rx) = mpsc::channel();
        let worker = Worker {
            world: mock_data::world(),
            runs: Vec::new(),
            checks: Vec::new(),
            out: ev_tx,
            wake,
        };
        thread::Builder::new()
            .name("rust-code-mock".into())
            .spawn(move || worker.run(&req_rx))
            .expect("failed to start the mock backend thread");
        Self {
            requests: req_tx,
            events: ev_rx,
        }
    }
}

impl Backend for MockBackend {
    fn send(&self, request: ClientRequest) {
        let _ = self.requests.send(request);
    }

    fn try_recv(&self) -> Option<ServerEvent> {
        self.events.try_recv().ok()
    }
}

pub struct MockSession {
    pub summary: SessionSummary,
    pub messages: Vec<Message>,
    pub details: SessionDetails,
    pub on_open: Option<mock_script::Script>,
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

    fn provider_mut(&mut self, kind: ProviderKind) -> &mut ProviderInfo {
        if let Some(i) = self.providers.iter().position(|p| p.kind == kind) {
            return &mut self.providers[i];
        }
        self.providers.push(ProviderInfo::new(kind));
        self.providers.last_mut().expect("just pushed")
    }

    fn sync_models(&mut self) {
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

    fn models_of(&self, kind: ProviderKind) -> u32 {
        self.models.iter().filter(|m| m.provider == kind).count() as u32
    }

    fn details(&self, id: SessionId) -> Option<SessionDetails> {
        let mut details = self
            .sessions
            .iter()
            .find(|s| s.summary.id == id)?
            .details
            .clone();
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

    fn session_mut(&mut self, id: SessionId) -> Option<&mut MockSession> {
        self.sessions.iter_mut().find(|s| s.summary.id == id)
    }

    fn record(&mut self, ev: &ServerEvent) {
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

#[derive(Clone, Copy, PartialEq, Eq)]
enum RunKey {
    Reply(SessionId),
    Process(ProcessId),
}

struct Run {
    key: RunKey,
    steps: VecDeque<(Instant, ServerEvent)>,
}

struct Worker {
    world: World,
    runs: Vec<Run>,
    checks: Vec<(Instant, ProviderKind, ProviderStatus)>,
    out: Sender<ServerEvent>,
    wake: Waker,
}

impl Worker {
    fn run(mut self, requests: &Receiver<ClientRequest>) {
        loop {
            let timeout = self.next_due().map_or(Duration::from_secs(3600), |t| {
                t.saturating_duration_since(Instant::now())
            });
            match requests.recv_timeout(timeout) {
                Ok(req) => self.handle(req),
                Err(RecvTimeoutError::Timeout) => {}
                Err(RecvTimeoutError::Disconnected) => return,
            }
            self.advance();
        }
    }

    fn next_due(&self) -> Option<Instant> {
        self.runs
            .iter()
            .filter_map(|r| r.steps.front().map(|(t, _)| *t))
            .chain(self.checks.iter().map(|(t, ..)| *t))
            .min()
    }

    fn publish_providers(&mut self) {
        self.world.sync_models();
        self.emit(ServerEvent::Providers(self.world.providers.clone()));
        self.emit(ServerEvent::Models(self.world.models.clone()));
    }

    fn check_provider(&mut self, kind: ProviderKind, key_ok: Option<bool>) {
        let models = self.world.models_of(kind);
        let p = self.world.provider_mut(kind);
        let result = if !kind.needs_key() {
            ProviderStatus::Failed(format!("Can't reach {}", p.base_url))
        } else if p.key_hint.is_none() {
            ProviderStatus::NotConfigured
        } else if key_ok == Some(false) {
            ProviderStatus::Failed("The key was rejected (401 Unauthorized)".into())
        } else {
            ProviderStatus::Connected { models }
        };
        p.status = ProviderStatus::Checking;
        self.checks.retain(|(_, k, _)| *k != kind);
        self.checks
            .push((Instant::now() + Duration::from_millis(900), kind, result));
        self.publish_providers();
    }

    fn emit(&mut self, mut ev: ServerEvent) {
        if let ServerEvent::DetailsChanged { session, details } = &mut ev
            && let Some(current) = self.world.details(*session)
        {
            details.processes = current.processes;
        }
        self.world.record(&ev);
        if self.out.send(ev).is_ok() {
            (self.wake)();
        }
    }

    fn advance(&mut self) {
        let now = Instant::now();
        let mut due = Vec::new();
        for run in &mut self.runs {
            while run.steps.front().is_some_and(|(t, _)| *t <= now) {
                if let Some((_, ev)) = run.steps.pop_front() {
                    due.push(ev);
                }
            }
        }
        self.runs.retain(|r| !r.steps.is_empty());
        for ev in due {
            self.emit(ev);
        }
        let (ready, waiting): (Vec<_>, Vec<_>) =
            self.checks.drain(..).partition(|(t, ..)| *t <= now);
        self.checks = waiting;
        if !ready.is_empty() {
            for (_, kind, status) in ready {
                self.world.provider_mut(kind).status = status;
            }
            self.publish_providers();
        }
    }

    fn start(&mut self, key: RunKey, script: mock_script::Script) {
        self.runs.retain(|r| r.key != key);
        let mut at = Instant::now();
        let steps = script
            .into_iter()
            .map(|(delay_ms, ev)| {
                at += Duration::from_millis(delay_ms);
                (at, ev)
            })
            .collect();
        self.runs.push(Run { key, steps });
    }

    fn handle(&mut self, req: ClientRequest) {
        match req {
            ClientRequest::Hello => {
                let list = self
                    .world
                    .sessions
                    .iter()
                    .map(|s| s.summary.clone())
                    .collect();
                self.emit(ServerEvent::Sessions(list));
                self.emit(ServerEvent::Models(self.world.models.clone()));
                self.emit(ServerEvent::Providers(self.world.providers.clone()));
            }
            ClientRequest::UpdateProvider(update) => {
                let key = update.api_key.filter(|k| !k.trim().is_empty());
                let p = self.world.provider_mut(update.kind);
                p.enabled = update.enabled;
                p.base_url = update.base_url;
                if let Some(k) = &key {
                    p.key_hint = Some(key_hint(k));
                }
                if update.enabled && (key.is_some() || !update.kind.needs_key()) {
                    let ok = key
                        .map(|k| k.trim().len() >= 16 && !k.trim().contains(char::is_whitespace));
                    self.check_provider(update.kind, ok);
                } else {
                    self.publish_providers();
                }
            }
            ClientRequest::TestProvider(kind) => self.check_provider(kind, None),
            ClientRequest::ForgetProviderKey(kind) => {
                let p = self.world.provider_mut(kind);
                p.key_hint = None;
                p.status = ProviderStatus::NotConfigured;
                self.checks.retain(|(_, k, _)| *k != kind);
                self.publish_providers();
            }
            ClientRequest::OpenSession(id) => {
                let Some(s) = self.world.session_mut(id) else {
                    self.emit(ServerEvent::Error {
                        session: Some(id),
                        message: "This session no longer exists.".into(),
                    });
                    return;
                };
                let summary = s.summary.clone();
                let messages = s.messages.clone();
                let script = s.on_open.take();
                let details = self.world.details(id).unwrap_or_default();
                self.emit(ServerEvent::SessionOpened {
                    summary,
                    messages,
                    details,
                });
                if let Some(script) = script {
                    self.start(RunKey::Reply(id), script);
                }
            }
            ClientRequest::NewSession {
                kind,
                workspace,
                title,
            } => {
                let id = SessionId(self.world.alloc());
                let summary = SessionSummary {
                    id,
                    kind,
                    title,
                    pinned: false,
                    activity: Activity::Idle,
                    workspace: if kind == SessionKind::Code {
                        workspace
                    } else {
                        None
                    },
                };
                self.world.sessions.insert(
                    0,
                    MockSession {
                        summary: summary.clone(),
                        messages: Vec::new(),
                        details: SessionDetails {
                            environment: "local".into(),
                            providers_connected: 2,
                            context_used: 0.02,
                            changes: Vec::new(),
                            processes: Vec::new(),
                        },
                        on_open: None,
                    },
                );
                self.emit(ServerEvent::SessionCreated(summary));
            }
            ClientRequest::SendPrompt {
                session,
                text,
                model,
                mode,
            } => {
                let Some(s) = self.world.session_mut(session) else {
                    return;
                };
                let kind = s.summary.kind;
                let details = s.details.clone();
                let reply = mock_script::reply(
                    &mut self.world,
                    session,
                    kind,
                    &text,
                    &model,
                    mode,
                    details,
                );
                self.start(RunKey::Reply(session), reply.script);
                for (id, script) in reply.background {
                    self.start(RunKey::Process(id), script);
                }
            }
            ClientRequest::Interrupt(session) => {
                let key = RunKey::Reply(session);
                let was_running = self.runs.iter().any(|r| r.key == key);
                self.runs.retain(|r| r.key != key);
                if was_running {
                    self.emit(ServerEvent::ActivityChanged {
                        session,
                        activity: Activity::Idle,
                    });
                }
            }
            ClientRequest::StopProcess { session, process } => {
                self.runs.retain(|r| r.key != RunKey::Process(process));
                let running = self
                    .world
                    .details(session)
                    .and_then(|d| d.processes.into_iter().find(|p| p.id == process))
                    .filter(|p| p.status.is_running());
                if let Some(mut p) = running {
                    p.status = ProcessStatus::Stopped;
                    p.output.push("^C".into());
                    self.emit(ServerEvent::ProcessUpdated {
                        session,
                        process: p,
                    });
                }
            }
            ClientRequest::ReadFile { session, path } => {
                let changed = self
                    .world
                    .details(session)
                    .is_some_and(|d| d.changes.iter().any(|c| c.path == path));
                self.emit(ServerEvent::FileRead {
                    session,
                    file: mock_data::file(&path, changed),
                });
            }
        }
    }
}
