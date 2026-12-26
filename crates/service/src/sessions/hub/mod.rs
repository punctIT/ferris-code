mod answering;
mod opening;
mod project;
mod publishing;
mod requests;

use std::path::PathBuf;
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender};
use std::time::{Duration, Instant};

use agent::provider::{Failure, Provider, RemoteModel};
use agent::subagent::Errand;
use agent::turn::{Pace, Progress, Words};
use common::{
    Activity, AskAbout, HowToAnswer, PageWish, Process, ProviderKind, Release, ServerEvent,
    SessionId,
};
use tokio::runtime::{Builder, Runtime};
use tokio::sync::oneshot;

use crate::consent::{LockChoice, ModelsForAgents, PerFolder, Trust};
use crate::mcp::McpServers;
use crate::providers::{Check, Providers, Usage};
use crate::releases::Releases;
use crate::search::Search;
use crate::server::{ClientId, Input};
use crate::sessions::Setup;
use crate::sessions::hub::answering::Asked;
use crate::sessions::hub::answering::{CalledBack, Ending, Hired};
use crate::sessions::hub::publishing::To;
use crate::sessions::hub::publishing::window::Window;
use crate::sessions::session::archive::Archive;
use crate::sessions::session::{Answered, Looked, Session};

pub use crate::sessions::hub::answering::Job;

const DONE_FOR: Duration = Duration::from_millis(3500);
const LONG_TIME: Duration = Duration::from_secs(3600);

pub enum News {
    Input(Input),
    Progress(SessionId, u64, Progress),
    Listening(SessionId, u64, oneshot::Sender<Words>),
    PageWanted(SessionId, u64, PageWish, Looked),
    PicturesKept(ClientId, SessionId, Asked, HowToAnswer),
    NotAPicture(ClientId, SessionId, String),
    Asked(SessionId, u64, AskAbout, Answered),
    HelperWanted(SessionId, u64, Errand, oneshot::Sender<Hired>),
    HelperBegan(SessionId, u64),
    HelperCalled(SessionId, u64, String, oneshot::Sender<CalledBack>),
    Finished(SessionId, u64, Ending),
    ProcessChanged(SessionId, Process),
    Checked(ProviderKind, u64, Result<Vec<RemoteModel>, Failure>),
    WindowSeen(SessionId, u64, u32),
    ServersChanged(Option<String>),
    SignInPage(ClientId, String),
    SignedIn(ProviderKind, Result<(), String>),
    GitWorked(String),
    ReleasesLooked(Result<Option<Release>, String>),
}

pub struct Hub {
    runtime: Runtime,
    client: Provider,
    pace: Pace,
    archive: Archive,
    providers: Providers,
    trust: Trust,
    lock: LockChoice,
    agent_models: ModelsForAgents,
    commands: PerFolder,
    tools: PerFolder,
    sites: PerFolder,
    mcp: McpServers,
    search: Search,
    usage: Usage,
    releases: Releases,
    home: Option<PathBuf>,
    sessions: Vec<Session>,
    windows: Vec<Window>,
    tell: Sender<News>,
    runs: u64,
    asks: u64,
    waited: u64,
    may_let_go: bool,
    opened: Vec<SessionId>,
}

impl Hub {
    pub fn new(setup: Setup, tell: Sender<News>) -> Result<Self, String> {
        let folder = setup.folder.as_deref();
        let runtime = Builder::new_multi_thread()
            .worker_threads(2)
            .thread_name("ferris-code agents")
            .enable_all()
            .build()
            .map_err(|err| err.to_string())?;
        let providers = Providers::load(folder, setup.keys.clone(), setup.plans_at);
        let client = Provider::new().map_err(|err| err.to_string())?;
        let client = client.with_plan(providers.plan().clone());
        let mut archive = Archive::new(folder);
        archive.forget_pasted();
        let known = archive.list();
        let is_there = |id: SessionId| known.iter().any(|(known, _)| *known == id);
        let sessions = known
            .iter()
            .filter(|(_, header)| header.parent.is_none_or(is_there))
            .map(|(id, header)| Session::new(*id, header.clone(), None))
            .collect();
        Ok(Self {
            runtime,
            client,
            pace: setup.pace,
            archive,
            providers,
            trust: Trust::load(folder),
            lock: LockChoice::load(folder),
            agent_models: ModelsForAgents::load(folder),
            commands: PerFolder::allowed_commands(folder),
            tools: PerFolder::allowed_tools(folder),
            sites: PerFolder::allowed_sites(folder),
            search: Search::load(folder, setup.keys.clone()),
            mcp: McpServers::load(folder, setup.keys),
            usage: Usage::load(folder),
            releases: Releases::load(folder, setup.releases_at),
            home: setup.home,
            sessions,
            windows: Vec::new(),
            tell,
            runs: 0,
            asks: 0,
            waited: 0,
            may_let_go: false,
            opened: Vec::new(),
        })
    }

    pub fn run(mut self, news: &Receiver<News>) {
        let checks = self.providers.check_all();
        self.start(checks);
        loop {
            match news.recv_timeout(self.until_due()) {
                Ok(News::Input(Input::Quit)) | Err(RecvTimeoutError::Disconnected) => break,
                Ok(news) => self.handle(news),
                Err(RecvTimeoutError::Timeout) => {}
            }
            self.do_what_is_due();
        }
        let running: Vec<SessionId> = self
            .sessions
            .iter()
            .filter(|s| s.run.is_some() && !s.summary.is_helper())
            .map(|s| s.summary.id)
            .collect();
        for id in running {
            self.interrupt(id);
        }
        for session in &self.sessions {
            session.kit.commands.stop_all();
        }
        self.mcp.stop_all();
        self.runtime.shutdown_background();
    }

    fn until_due(&self) -> Duration {
        self.sessions
            .iter()
            .filter_map(|s| s.rest_at)
            .chain(self.providers.next_check())
            .chain(self.mcp.next_rest())
            .chain(self.releases.next_look())
            .min()
            .map_or(LONG_TIME, |at| at.saturating_duration_since(Instant::now()))
    }

    fn do_what_is_due(&mut self) {
        let now = Instant::now();
        let rested: Vec<SessionId> = self
            .sessions
            .iter()
            .filter(|s| s.rest_at.is_some_and(|at| at <= now))
            .map(|s| s.summary.id)
            .collect();
        for id in rested {
            self.set_activity(id, Activity::Idle);
        }
        let checks = self.providers.due(now);
        if !checks.is_empty() {
            self.start(checks);
            self.publish_providers();
        }
        if self.mcp.next_rest().is_some_and(|at| at <= now) {
            self.rest_servers(now);
        }
        if self.releases.next_look().is_some_and(|at| at <= now) {
            self.look_for_release();
        }
        self.let_go_of_the_unused();
    }

    fn handle(&mut self, news: News) {
        match news {
            News::Input(Input::Joined(app, events)) => {
                self.windows.push(Window::new(app, events));
                self.emit(To::Only(app), &ServerEvent::Welcome(self.welcome()));
            }
            News::Input(Input::Asked(app, request)) => self.answer_app(app, request),
            News::Input(Input::Left(app)) => {
                self.windows.retain(|window| window.app != app);
                self.may_let_go = true;
            }
            News::Input(Input::Quit) => {}
            News::Progress(id, number, progress) => {
                if self.is_current(id, number) {
                    self.progress(id, progress);
                }
            }
            News::Listening(id, number, heard) => {
                if self.is_current(id, number) {
                    self.listening(id, heard);
                }
            }
            News::PageWanted(id, number, wish, looked) => {
                if self.is_current(id, number) {
                    self.page_wanted(id, wish, looked);
                }
            }
            News::PicturesKept(app, id, asked, how) => self.prompt(app, id, asked, &how),
            News::NotAPicture(app, id, problem) => {
                self.complain(To::Only(app), Some(id), problem);
            }
            News::Asked(id, number, about, answered) => {
                if self.is_current(id, number) {
                    self.asked(id, about, answered);
                }
            }
            News::HelperWanted(id, number, errand, ready) => {
                if self.is_current(id, number) {
                    self.helper_wanted(id, errand, ready);
                }
            }
            News::HelperCalled(id, number, title, ready) => {
                if self.is_current(id, number) {
                    self.helper_called(id, &title, ready);
                }
            }
            News::HelperBegan(id, number) => {
                if self.is_current(id, number) {
                    self.helper_began(id);
                }
            }
            News::Finished(id, number, ending) => {
                if self.is_current(id, number) {
                    self.finished(id, ending);
                }
            }
            News::ProcessChanged(id, process) => {
                for session in [id].into_iter().chain(self.children_of(id)) {
                    let process = process.clone();
                    let updated = ServerEvent::ProcessUpdated { session, process };
                    self.emit(To::Everyone, &updated);
                }
            }
            News::ServersChanged(folder) => self.publish_servers(&folder),
            News::SignInPage(app, page) => {
                self.emit(To::Only(app), &ServerEvent::SignInPage(page));
            }
            News::SignedIn(kind, visit) => {
                let check = self.providers.visit_ended(kind, visit);
                self.start(check.into_iter().collect());
                self.publish_providers();
            }
            News::GitWorked(folder) => self.learn_branches(&folder),
            News::ReleasesLooked(found) => {
                self.releases.looked(found);
                self.publish_releases();
            }
            News::WindowSeen(id, number, tokens) => {
                if self.is_current(id, number) {
                    self.window_seen(id, tokens);
                }
            }
            News::Checked(kind, number, result) => {
                if self.providers.checked(kind, number, result) {
                    self.publish_providers();
                }
            }
        }
    }

    fn session(&self, id: SessionId) -> Option<&Session> {
        self.sessions.iter().find(|s| s.summary.id == id)
    }

    fn session_mut(&mut self, id: SessionId) -> Option<&mut Session> {
        self.sessions.iter_mut().find(|s| s.summary.id == id)
    }

    fn is_current(&self, id: SessionId, number: u64) -> bool {
        let run = self.session(id).and_then(|s| s.run.as_ref());
        run.is_some_and(|run| run.number == number)
    }

    fn set_activity(&mut self, id: SessionId, activity: Activity) {
        let Some(session) = self.session_mut(id) else {
            return;
        };
        let activity = if activity.is_busy() && session.has_open_asks() {
            Activity::NeedsInput
        } else {
            activity
        };
        session.rest_at = (activity == Activity::Done).then(|| Instant::now() + DONE_FOR);
        if session.summary.activity != activity {
            session.is_now(activity);
            let changed = ServerEvent::ActivityChanged {
                session: id,
                activity,
            };
            self.emit(To::Everyone, &changed);
        }
        self.helper_is_now(id, activity);
    }

    fn start(&self, checks: Vec<Check>) {
        for check in checks {
            let (client, tell) = (self.client.clone(), self.tell.clone());
            self.runtime.spawn(async move {
                let result = client.models(&check.endpoint).await;
                let _ = tell.send(News::Checked(check.kind, check.number, result));
            });
        }
    }

    fn bring_forward(&mut self, id: SessionId) {
        if let Some(place) = self.sessions.iter().position(|s| s.summary.id == id)
            && place > 0
        {
            self.sessions[..=place].rotate_right(1);
            self.emit(To::Everyone, &ServerEvent::Sessions(self.summaries()));
        }
    }
}
