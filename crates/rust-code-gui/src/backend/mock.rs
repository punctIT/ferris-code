//! Un backend fals, pentru GUI până e gata `service`.
//!
//! Rulează pe un thread separat, ca un service adevărat: ține sesiunile în memorie și
//! "răspunde" cu scripturi (text care curge, pași, fișiere scrise, comenzi rulate).

use std::collections::{HashMap, VecDeque};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::thread;
use std::time::{Duration, Instant};

use common::{
    Activity, Block, ClientRequest, Message, MessageId, ProcessId, ProcessStatus, ServerEvent,
    SessionDetails, SessionId, SessionKind, SessionSummary,
};

use super::{Backend, Waker, mock_data, mock_script};

pub struct MockBackend {
    requests: Sender<ClientRequest>,
    events: Receiver<ServerEvent>,
}

impl MockBackend {
    /// Pornește thread-ul. `wake` e chemat după fiecare eveniment trimis.
    pub fn spawn(wake: Waker) -> Self {
        let (req_tx, req_rx) = mpsc::channel();
        let (ev_tx, ev_rx) = mpsc::channel();
        let worker = Worker {
            world: mock_data::world(),
            runs: Vec::new(),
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
        // dacă thread-ul s-a oprit, nu avem ce face; GUI-ul merge mai departe
        let _ = self.requests.send(request);
    }

    fn try_recv(&self) -> Option<ServerEvent> {
        self.events.try_recv().ok()
    }
}

/// O sesiune ținută de backend.
pub struct MockSession {
    pub summary: SessionSummary,
    pub messages: Vec<Message>,
    pub details: SessionDetails,
    /// Un script care pornește prima dată când e deschisă sesiunea (ca să se vadă ceva mișcând).
    pub on_open: Option<mock_script::Script>,
}

/// Toate datele backend-ului.
pub struct World {
    pub sessions: Vec<MockSession>,
    pub models: Vec<common::ModelInfo>,
    pub next_id: u64,
    /// Când a pornit fiecare comandă care rulează (ca timpul să curgă și cât sesiunea e închisă).
    started: HashMap<ProcessId, Instant>,
}

impl World {
    pub fn new(sessions: Vec<MockSession>, models: Vec<common::ModelInfo>, next_id: u64) -> Self {
        let now = Instant::now();
        let started = sessions
            .iter()
            .flat_map(|s| &s.details.processes)
            .filter(|p| p.status.is_running())
            .map(|p| (p.id, now - Duration::from_secs(p.elapsed_secs)))
            .collect();
        Self {
            sessions,
            models,
            next_id,
            started,
        }
    }

    /// Detaliile unei sesiuni, cu timpul la zi pentru comenzile care rulează.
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

    /// Ține minte efectul unui eveniment, ca sesiunea redeschisă să arate la fel.
    fn record(&mut self, ev: &ServerEvent) {
        match ev {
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

/// Ce fel de script rulează: răspunsul unei sesiuni sau o comandă din fundal.
#[derive(Clone, Copy, PartialEq, Eq)]
enum RunKey {
    Reply(SessionId),
    Process(ProcessId),
}

/// Un script care rulează: evenimentele lui, fiecare cu momentul la care pleacă.
struct Run {
    key: RunKey,
    steps: VecDeque<(Instant, ServerEvent)>,
}

struct Worker {
    world: World,
    runs: Vec<Run>,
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
            .min()
    }

    fn emit(&mut self, mut ev: ServerEvent) {
        // scripturile nu știu ce comenzi au pornit între timp: lista de procese e a lumii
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

    /// Trimite pașii scripturilor care au ajuns la timp.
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
    }

    fn start(&mut self, key: RunKey, script: mock_script::Script) {
        // un singur script pentru fiecare răspuns / comandă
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
                // oprește doar răspunsul; comenzile din fundal merg mai departe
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
