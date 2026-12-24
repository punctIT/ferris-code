use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, PoisonError};

use reqwest::Url;
use serde_json::Value;
use tokio::select;
use tokio::sync::watch;
use tokio::task::AbortHandle;
use tokio::time::timeout;

use crate::mcp::connection::messages::OTHER_HEADERS;
use crate::mcp::connection::{Connection, LONGEST_START};
use crate::mcp::definition::{Definition, Place};
use crate::mcp::login::Login;
use crate::mcp::servers::{Allowance, Around};
use crate::mcp::tool::{Answer, ServedTool};
use crate::mcp::transport::Problem;

const NOT_RUNNING: &str = "It isn't running now. It starts again with the next message.";

#[derive(Clone)]
pub enum State {
    Resting,
    Starting,
    Ready(Ready),
    NeedsSignIn,
    SigningIn,
    Failed { why: String, words: Vec<String> },
}

#[derive(Clone)]
pub struct Ready {
    connection: Arc<Connection>,
    pub tools: Vec<Arc<ServedTool>>,
}

pub struct Server {
    pub definition: Definition,
    around: Around,
    allowance: Mutex<Allowance>,
    allowed_for_now: AtomicBool,
    refused_for_now: AtomicBool,
    state: watch::Sender<State>,
    keeper: Mutex<Option<AbortHandle>>,
}

impl Server {
    pub(super) fn new(definition: Definition, around: Around) -> Self {
        Self {
            definition,
            around,
            allowance: Mutex::new(Allowance::Off),
            allowed_for_now: AtomicBool::new(false),
            refused_for_now: AtomicBool::new(false),
            state: watch::Sender::new(State::Resting),
            keeper: Mutex::default(),
        }
    }

    pub fn state(&self) -> State {
        self.state.borrow().clone()
    }

    pub fn news(&self) -> watch::Receiver<State> {
        self.state.subscribe()
    }

    fn set(&self, state: State) {
        self.state.send_replace(state);
        (self.around.tell)();
    }

    pub fn allowance(&self) -> Allowance {
        let known = *self
            .allowance
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        if known == Allowance::Wanted && self.allowed_for_now.load(Ordering::Relaxed) {
            Allowance::Given
        } else {
            known
        }
    }

    pub(super) fn set_allowance(&self, allowance: Allowance) {
        *self
            .allowance
            .lock()
            .unwrap_or_else(PoisonError::into_inner) = allowance;
        if self.allowance() != Allowance::Given {
            self.stop();
        }
    }

    pub fn allow_for_now(&self) {
        self.allowed_for_now.store(true, Ordering::Relaxed);
    }

    pub fn refuse_for_now(&self) {
        self.refused_for_now.store(true, Ordering::Relaxed);
    }

    pub fn has_to_ask(&self) -> bool {
        let refused = self.refused_for_now.load(Ordering::Relaxed);
        let can_start = !matches!(self.definition.place, Place::Wrong(_));
        self.allowance() == Allowance::Wanted && can_start && !refused
    }

    pub fn start(self: &Arc<Self>) {
        if self.allowance() != Allowance::Given {
            return;
        }
        if self.begin(State::Starting, |state| match state {
            State::Resting | State::Failed { .. } => true,
            State::NeedsSignIn => self.is_signed_in(),
            _ => false,
        }) {
            let keeper = self.around.runtime.spawn(self.clone().keep());
            self.keep_with(Some(keeper.abort_handle()));
        }
    }

    fn begin(&self, next: State, may: impl Fn(&State) -> bool) -> bool {
        let begins = self.state.send_if_modified(|state| {
            let begins = may(state);
            if begins {
                *state = next;
            }
            begins
        });
        if begins {
            (self.around.tell)();
        }
        begins
    }

    fn login(&self) -> Option<Arc<Login>> {
        let Place::Address { url, .. } = self.definition.ready() else {
            return None;
        };
        let url = Url::parse(url.trim()).ok()?;
        Some(self.around.logins.at(&url))
    }

    pub fn is_signed_in(&self) -> bool {
        self.login().is_some_and(|login| login.is_in())
    }

    pub fn sign_in(self: &Arc<Self>, show: impl Fn(String) + Send + Sync + 'static) {
        let Some(login) = self.login() else {
            return;
        };
        let asked = |state: &State| matches!(state, State::NeedsSignIn);
        if self.allowance() != Allowance::Given || !self.begin(State::SigningIn, asked) {
            return;
        }
        let server = self.clone();
        let keeper = self.around.runtime.spawn(async move {
            match login.sign_in(&server.around.http, &show).await {
                Ok(()) => {
                    server.set(State::Starting);
                    server.keep().await;
                }
                Err(why) => server.set(State::Failed {
                    why,
                    words: Vec::new(),
                }),
            }
        });
        self.keep_with(Some(keeper.abort_handle()));
    }

    pub fn give_up_signing_in(&self) {
        if self.begin(State::NeedsSignIn, |state| {
            matches!(state, State::SigningIn)
        }) {
            self.keep_with(None);
        }
    }

    pub fn sign_out(self: &Arc<Self>) {
        let Some(login) = self.login().filter(|login| login.is_in()) else {
            return;
        };
        self.stop();
        let server = self.clone();
        self.around.runtime.spawn(async move {
            login.sign_out(&server.around.http).await;
            server.start();
        });
    }

    pub fn stop(&self) {
        let _inside = self.around.runtime.enter();
        self.keep_with(None);
        if !matches!(*self.state.borrow(), State::Resting) {
            self.set(State::Resting);
        }
    }

    fn keep_with(&self, keeper: Option<AbortHandle>) {
        let mut known = self.keeper.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(old) = std::mem::replace(&mut *known, keeper) {
            old.abort();
        }
    }

    async fn keep(self: Arc<Self>) {
        let opened = timeout(LONGEST_START, self.open()).await;
        let ready = match opened.unwrap_or(Err(Problem::NoAnswer(LONGEST_START))) {
            Ok(ready) => ready,
            Err(Problem::SignInNeeded) => return self.set(State::NeedsSignIn),
            Err(problem) => {
                self.set(State::Failed {
                    why: problem.to_string(),
                    words: problem.details().to_vec(),
                });
                return;
            }
        };
        let connection = ready.connection.clone();
        self.set(State::Ready(ready));
        let tools_changed = connection.tools_changed();
        loop {
            select! {
                () = ended(&connection) => {
                    self.set(State::Resting);
                    return;
                }
                () = tools_changed.notified() => {
                    if let Ok(ready) = self.look_at(connection.clone()).await {
                        self.set(State::Ready(ready));
                    }
                }
            }
        }
    }

    async fn open(&self) -> Result<Ready, Problem> {
        let place = self.definition.ready();
        let folder = self.around.folder.as_deref();
        let Around { http, logins, .. } = &self.around;
        let connection = Connection::open(&place, folder, http, logins).await?;
        self.look_at(Arc::new(connection)).await
    }

    async fn look_at(&self, connection: Arc<Connection>) -> Result<Ready, Problem> {
        let written = connection.tools().await?;
        let name = &self.definition.name;
        let tools = ServedTool::all(name, &written, connection.mirrors_input());
        Ok(Ready { connection, tools })
    }

    fn ready(&self) -> Option<Ready> {
        match &*self.state.borrow() {
            State::Ready(ready) => Some(ready.clone()),
            _ => None,
        }
    }

    pub fn tools(&self) -> Vec<Arc<ServedTool>> {
        self.ready().map(|ready| ready.tools).unwrap_or_default()
    }

    pub fn about(&self) -> Option<String> {
        self.ready()?.connection.about.clone()
    }

    pub async fn call(&self, tool: &ServedTool, input: &Value) -> Result<Answer, Problem> {
        let not_running = || Problem::Other(NOT_RUNNING.into());
        let ready = self.ready().ok_or_else(not_running)?;
        let connection = ready.connection;
        let answer = match connection.call(tool, input).await {
            Err(Problem::Refused(refusal)) if refusal.code == OTHER_HEADERS => {
                let fresh = self.look_at(connection.clone()).await?;
                let mut tools = fresh.tools.iter();
                let same = tools.find(|fresh| fresh.name == tool.name).cloned();
                self.set(State::Ready(fresh));
                let tool = same.ok_or(Problem::Refused(refusal))?;
                connection.call(&tool, input).await
            }
            answer => answer,
        };
        if let Err(Problem::SignInNeeded) = answer {
            self.keep_with(None);
            self.set(State::NeedsSignIn);
        }
        answer.map(|answer| Answer::read(&answer))
    }
}

async fn ended(connection: &Connection) {
    match connection.closed() {
        Some(mut closed) => {
            let _ = closed.wait_for(|closed| *closed).await;
        }
        None => std::future::pending().await,
    }
}
