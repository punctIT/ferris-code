use std::collections::VecDeque;
use std::path::Path;
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender};
use std::time::{Duration, Instant};

use common::{
    Activity, ClientRequest, FolderInfo, ProcessId, ProcessStatus, ProviderKind, ProviderStatus,
    ServerEvent, SessionDetails, SessionId, SessionKind, SessionSummary, Welcome, key_hint,
};

use crate::git;
use crate::mock::world::{MockSession, World};
use crate::mock::{ClientId, Input, replies, sample_data, script};

#[derive(Clone, Copy, PartialEq, Eq)]
enum RunKey {
    Reply(SessionId),
    Process(ProcessId),
}

#[derive(Clone, Copy)]
enum To {
    Everyone,
    Only(ClientId),
    Others(ClientId),
}

struct Run {
    key: RunKey,
    steps: VecDeque<(Instant, ServerEvent)>,
}

pub(super) struct Worker {
    world: World,
    runs: Vec<Run>,
    checks: Vec<(Instant, ProviderKind, ProviderStatus)>,
    clients: Vec<(ClientId, Sender<ServerEvent>)>,
}

impl Worker {
    pub(super) fn new(world: World) -> Self {
        Self {
            world,
            runs: Vec::new(),
            checks: Vec::new(),
            clients: Vec::new(),
        }
    }

    pub(super) fn run(mut self, inputs: &Receiver<Input>) {
        loop {
            let timeout = self.next_due().map_or(Duration::from_secs(3600), |t| {
                t.saturating_duration_since(Instant::now())
            });
            match inputs.recv_timeout(timeout) {
                Ok(Input::Joined(client, events)) => {
                    self.clients.push((client, events));
                    self.emit(To::Only(client), ServerEvent::Welcome(self.welcome()));
                }
                Ok(Input::Asked(client, request)) => self.handle(client, request),
                Ok(Input::Left(client)) => self.clients.retain(|(id, _)| *id != client),
                Err(RecvTimeoutError::Timeout) => {}
                Err(RecvTimeoutError::Disconnected) => return,
            }
            self.advance();
        }
    }

    fn summaries(&self) -> Vec<SessionSummary> {
        let sessions = self.world.sessions.iter();
        sessions.map(|s| s.summary.clone()).collect()
    }

    fn welcome(&self) -> Welcome {
        Welcome {
            version: env!("CARGO_PKG_VERSION").into(),
            about: "sample data".into(),
            sessions: self.summaries(),
            models: self.world.models.clone(),
            default_model: sample_data::DEFAULT_MODEL.into(),
            providers: self.world.providers.clone(),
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
        self.emit(
            To::Everyone,
            ServerEvent::Providers(self.world.providers.clone()),
        );
        self.emit(To::Everyone, ServerEvent::Models(self.world.models.clone()));
    }

    fn check_provider(&mut self, kind: ProviderKind, key_ok: Option<bool>) {
        let models = self.world.models_of(kind);
        let Some(p) = self.world.provider_mut(kind) else {
            return;
        };
        let result = if !p.needs_key {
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

    fn emit(&mut self, to: To, mut ev: ServerEvent) {
        if let ServerEvent::DetailsChanged { session, details } = &mut ev
            && let Some(current) = self.world.details(*session)
        {
            details.processes = current.processes;
            details.providers_connected = current.providers_connected;
        }
        self.world.record(&ev);
        for (client, events) in &self.clients {
            let wanted = match to {
                To::Everyone => true,
                To::Only(id) => id == *client,
                To::Others(id) => id != *client,
            };
            if wanted {
                let _ = events.send(ev.clone());
            }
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
            self.emit(To::Everyone, ev);
        }
        let (ready, waiting): (Vec<_>, Vec<_>) =
            self.checks.drain(..).partition(|(t, ..)| *t <= now);
        self.checks = waiting;
        if !ready.is_empty() {
            for (_, kind, status) in ready {
                if let Some(p) = self.world.provider_mut(kind) {
                    p.status = status;
                }
            }
            self.publish_providers();
        }
    }

    fn start(&mut self, key: RunKey, script: script::Script) {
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

    fn handle(&mut self, client: ClientId, req: ClientRequest) {
        match req {
            ClientRequest::UpdateProvider(update) => {
                let key = update.api_key.filter(|k| !k.trim().is_empty());
                let Some(p) = self.world.provider_mut(update.kind) else {
                    return;
                };
                p.enabled = update.enabled;
                p.base_url = update.base_url;
                if let Some(k) = &key {
                    p.key_hint = Some(key_hint(k));
                }
                if update.enabled && (key.is_some() || !p.needs_key) {
                    let ok = key
                        .map(|k| k.trim().len() >= 16 && !k.trim().contains(char::is_whitespace));
                    self.check_provider(update.kind, ok);
                } else {
                    self.publish_providers();
                }
            }
            ClientRequest::TestProvider(kind) => self.check_provider(kind, None),
            ClientRequest::ForgetProviderKey(kind) => {
                let Some(p) = self.world.provider_mut(kind) else {
                    return;
                };
                p.key_hint = None;
                p.status = ProviderStatus::NotConfigured;
                self.checks.retain(|(_, k, _)| *k != kind);
                self.publish_providers();
            }
            ClientRequest::OpenSession(id) => {
                let Some(s) = self.world.session_mut(id) else {
                    self.emit(
                        To::Only(client),
                        ServerEvent::Error {
                            session: Some(id),
                            message: "This session no longer exists.".into(),
                        },
                    );
                    return;
                };
                let summary = s.summary.clone();
                let messages = s.messages.clone();
                let script = s.on_open.take();
                let details = self.world.details(id).unwrap_or_default();
                self.emit(
                    To::Only(client),
                    ServerEvent::SessionOpened {
                        summary,
                        messages,
                        details,
                    },
                );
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
                            providers_connected: 0,
                            context_used: 0.02,
                            changes: Vec::new(),
                            processes: Vec::new(),
                        },
                        on_open: None,
                    },
                );
                self.emit(To::Only(client), ServerEvent::SessionCreated(summary));
                let list = self.summaries();
                self.emit(To::Others(client), ServerEvent::Sessions(list));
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
                let reply =
                    replies::reply(&mut self.world, session, kind, &text, &model, mode, details);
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
                    self.emit(
                        To::Everyone,
                        ServerEvent::ActivityChanged {
                            session,
                            activity: Activity::Idle,
                        },
                    );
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
                    self.emit(
                        To::Everyone,
                        ServerEvent::ProcessUpdated {
                            session,
                            process: p,
                        },
                    );
                }
            }
            ClientRequest::ReadFolder(path) => {
                let repository =
                    sample_data::repository(&path).or_else(|| git::read(Path::new(&path)));
                let info = FolderInfo { path, repository };
                self.emit(To::Only(client), ServerEvent::FolderRead(info));
            }
            ClientRequest::ReadFile { session, path } => {
                let changed = self
                    .world
                    .details(session)
                    .is_some_and(|d| d.changes.iter().any(|c| c.path == path));
                self.emit(
                    To::Only(client),
                    ServerEvent::FileRead {
                        session,
                        file: sample_data::file(&path, changed),
                    },
                );
            }
        }
    }
}
