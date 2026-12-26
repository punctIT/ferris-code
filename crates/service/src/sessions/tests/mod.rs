mod conversation;
mod project;
mod services;
mod subagents;

use std::path::PathBuf;
use std::sync::Arc;
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use agent::fake::{FakeModel, Reply, TestFolder};
use agent::provider::PlanSite;
use agent::turn::Pace;
use agent::web::ReleaseSite;
use common::{
    Activity, AgentModels, Ask, AskReply, Block, Choice, ClientRequest, HowToAnswer, Message,
    PermissionMode, ProviderKind, ProviderStatus, ProviderUpdate, Role, ServerEvent, SessionId,
    SessionKind, ToolStatus, Welcome, Workspace,
};

use crate::server::Input;
use crate::sessions::{self, Setup};
use crate::storage::MemoryKeys;

const MODEL: &str = "groq/fake-1";
const PATIENCE: Duration = Duration::from_secs(20);

struct App {
    inputs: Sender<Input>,
    events: Receiver<ServerEvent>,
    service: JoinHandle<()>,
    welcome: Welcome,
}

fn how(mode: PermissionMode) -> HowToAnswer {
    HowToAnswer {
        choice: Choice {
            model: MODEL.into(),
            mode,
            thinking: true,
            effort: None,
        },
        agents: AgentModels::default(),
    }
}

impl App {
    fn start(folder: PathBuf, keys: &MemoryKeys) -> Self {
        Self::start_with(folder, keys, PlanSite::default(), None)
    }

    fn start_with(
        folder: PathBuf,
        keys: &MemoryKeys,
        plans_at: PlanSite,
        releases_at: Option<ReleaseSite>,
    ) -> Self {
        let (inputs, queue) = mpsc::channel();
        let setup = Setup {
            releases_at,
            home: Some(folder.join("home")),
            folder: Some(folder),
            keys: Arc::new(keys.clone()),
            pace: Pace(Duration::from_millis(4)),
            plans_at,
        };
        let service = thread::spawn(move || sessions::run(queue, setup).unwrap());
        let (tell, events) = mpsc::channel();
        inputs.send(Input::Joined(1, tell)).unwrap();
        let Ok(ServerEvent::Welcome(welcome)) = events.recv_timeout(PATIENCE) else {
            panic!("the first event is the welcome");
        };
        Self {
            inputs,
            events,
            service,
            welcome,
        }
    }

    fn ask(&self, request: ClientRequest) {
        self.inputs.send(Input::Asked(1, request)).unwrap();
    }

    #[track_caller]
    fn wait_for<T>(&self, mut found: impl FnMut(ServerEvent) -> Option<T>) -> T {
        let end = Instant::now() + PATIENCE;
        loop {
            let left = end.saturating_duration_since(Instant::now());
            let event = self.events.recv_timeout(left).expect("it never happened");
            if let Some(found) = found(event) {
                return found;
            }
        }
    }

    #[track_caller]
    fn connect(&self, model: &FakeModel) {
        model.offer(&["fake-1", "whisper-1"]);
        self.save_key(&model.url());
        for forgotten in [true, false] {
            self.wait_for(|event| match event {
                ServerEvent::Models { models, .. } => {
                    (models.is_empty() == forgotten).then_some(())
                }
                _ => None,
            });
        }
    }

    fn save_key(&self, url: &str) {
        self.ask(ClientRequest::UpdateProvider(ProviderUpdate {
            kind: ProviderKind::Groq,
            enabled: true,
            api_key: Some("gsk_0123456789".into()),
            base_url: url.into(),
        }));
    }

    #[track_caller]
    fn new_session(&self) -> SessionId {
        self.ask(ClientRequest::NewSession {
            kind: SessionKind::Chat,
            workspace: None,
            title: "Talk".into(),
        });
        self.opened()
    }

    #[track_caller]
    fn new_project(&self, folder: PathBuf) -> SessionId {
        let folder = folder.display().to_string();
        self.ask(ClientRequest::TrustFolder(folder.clone()));
        self.ask(ClientRequest::NewSession {
            kind: SessionKind::Code,
            workspace: Some(Workspace {
                folder,
                branch: None,
            }),
            title: "Work".into(),
        });
        self.opened()
    }

    #[track_caller]
    fn opened(&self) -> SessionId {
        let session = self.wait_for(|event| match event {
            ServerEvent::SessionCreated(summary) => Some(summary.id),
            _ => None,
        });
        self.messages(session);
        session
    }

    #[track_caller]
    fn wait_for_ask(&self) -> Ask {
        self.wait_for(|event| match event {
            ServerEvent::AskOpened { ask, .. } => Some(ask),
            _ => None,
        })
    }

    fn retry(&self, session: SessionId) {
        self.ask(ClientRequest::Retry {
            session,
            how: how(PermissionMode::default()),
        });
    }

    fn say(&self, session: SessionId, text: &str) {
        self.ask(ClientRequest::SendPrompt {
            session,
            text: text.into(),
            pictures: Vec::new(),
            how: how(PermissionMode::default()),
        });
    }

    #[track_caller]
    fn wait_until(&self, wanted: Activity) {
        self.wait_for(|event| match event {
            ServerEvent::ActivityChanged { activity, .. } => (activity == wanted).then_some(()),
            _ => None,
        });
    }

    #[track_caller]
    fn messages(&self, session: SessionId) -> Vec<(Role, Vec<Block>)> {
        self.ask(ClientRequest::OpenSession(session));
        let messages: Vec<Message> = self.wait_for(|event| match event {
            ServerEvent::SessionOpened { messages, .. } => Some(messages),
            _ => None,
        });
        messages.into_iter().map(|m| (m.role, m.blocks)).collect()
    }

    fn quit(self) {
        self.inputs.send(Input::Quit).unwrap();
        self.service.join().unwrap();
    }
}

fn user(text: &str) -> (Role, Vec<Block>) {
    (Role::User, vec![Block::Text(text.into())])
}

fn assistant(text: &str) -> (Role, Vec<Block>) {
    (Role::Assistant, vec![Block::Text(text.into())])
}

fn notice(messages: &[(Role, Vec<Block>)]) -> &str {
    match messages.last().and_then(|(_, blocks)| blocks.last()) {
        Some(Block::Notice(notice)) => &notice.text,
        other => panic!("not a notice: {other:?}"),
    }
}

fn read(path: &str) -> Reply {
    Reply::calls(&[], &[("read_file", serde_json::json!({ "path": path }))])
}

fn tools(messages: &[(Role, Vec<Block>)]) -> Vec<(String, ToolStatus)> {
    let blocks = messages.iter().flat_map(|(_, blocks)| blocks);
    let tools = blocks.filter_map(|block| match block {
        Block::Tool(call) => Some((call.target.clone(), call.status)),
        _ => None,
    });
    tools.collect()
}
