mod events;
mod headers;

use std::collections::BTreeMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use reqwest::header::{ACCEPT, AUTHORIZATION, CONTENT_TYPE, HeaderMap, LOCATION};
use reqwest::{Client, RequestBuilder, Response, StatusCode, Url};
use serde_json::Value;
use tokio::runtime::Handle;
use tokio::sync::Notify;
use tokio::time::timeout;

use crate::mcp::line::address::events::Events;
use crate::mcp::line::{Problem, Question};
use crate::mcp::wire::{self, Heard, MODERN, TOOLS_CHANGED};
use crate::provider::{Key, is_safe};
pub use headers::encoded;

const BIGGEST_ANSWER: usize = 16 * 1024 * 1024;
const JUST_TOLD: Duration = Duration::from_secs(20);
const SESSION: &str = "mcp-session-id";
const VERSION: &str = "mcp-protocol-version";
const UNSAFE: &str =
    "The address has to start with https:// so that nobody else can read the key.";
const NOT_AN_ADDRESS: &str = "The address has to start with https://";
const TOO_BIG: &str = "Its answer is too big.";
const NO_ANSWER: &str = "It closed the connection before it answered.";

#[derive(Clone)]
pub struct Address(Arc<Inside>);

struct Inside {
    http: Client,
    url: Url,
    headers: HeaderMap,
    ids: AtomicU64,
    talk: Mutex<Talk>,
    tools_changed: Arc<Notify>,
}

#[derive(Default)]
struct Talk {
    session: Option<String>,
    version: Option<String>,
}

impl Address {
    pub fn new(
        url: &str,
        written: &BTreeMap<String, Key>,
        http: &Client,
    ) -> Result<Self, Problem> {
        let other = |why: &str| Problem::Other(why.into());
        let url = Url::parse(url.trim()).map_err(|_| other(NOT_AN_ADDRESS))?;
        let secret = !written.is_empty() || !url.username().is_empty();
        if !is_safe(url.as_str(), secret, true) {
            return Err(other(if secret { UNSAFE } else { NOT_AN_ADDRESS }));
        }
        Ok(Self(Arc::new(Inside {
            http: http.clone(),
            url,
            headers: headers::of(written)?,
            ids: AtomicU64::new(1),
            talk: Mutex::default(),
            tools_changed: Arc::default(),
        })))
    }

    fn talk(&self) -> MutexGuard<'_, Talk> {
        self.0.talk.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub fn agree_on(&self, version: &str) {
        self.talk().version = Some(version.to_owned());
    }

    pub fn start_over(&self) {
        *self.talk() = Talk::default();
    }

    pub fn tools_changed(&self) -> Arc<Notify> {
        self.0.tools_changed.clone()
    }

    fn post(&self, message: &Value) -> RequestBuilder {
        let request = self.0.http.post(self.0.url.clone());
        let request = request.headers(self.0.headers.clone());
        self.talk()
            .on(request)
            .header(ACCEPT, "application/json, text/event-stream")
            .json(message)
    }

    pub async fn tell(&self, method: &str) -> Result<(), Problem> {
        self.send_away(wire::notice(method, &Value::Null)).await
    }

    async fn send_away(&self, message: Value) -> Result<(), Problem> {
        let sent = timeout(JUST_TOLD, self.post(&message).send()).await;
        match sent {
            Ok(Ok(response)) if response.status().is_success() => Ok(()),
            Ok(Ok(response)) => Err(self.problem(response).await),
            Ok(Err(_)) => Err(Problem::Unreachable),
            Err(_) => Err(Problem::NoAnswer(JUST_TOLD)),
        }
    }

    pub async fn ask(&self, question: Question<'_>) -> Result<Value, Problem> {
        let id = self.0.ids.fetch_add(1, Ordering::Relaxed);
        let mut request = self.post(&wire::request(id, question.method, &question.params));
        for (name, value) in &question.headers {
            request = request.header(name, value);
        }
        let mut waiting = Waiting {
            address: self,
            id,
            over: self.talk().ends_with_the_connection(),
        };
        let answer = timeout(question.longest, self.answer(request, id)).await;
        waiting.over |= answer.is_ok();
        answer.unwrap_or(Err(Problem::NoAnswer(question.longest)))
    }

    async fn answer(&self, request: RequestBuilder, id: u64) -> Result<Value, Problem> {
        let mut response = request.send().await.map_err(|err| {
            if err.is_builder() {
                Problem::Other("The key has characters that can't be sent.".into())
            } else {
                Problem::Unreachable
            }
        })?;
        if !response.status().is_success() {
            return Err(self.problem(response).await);
        }
        if let Some(session) = response.headers().get(SESSION) {
            self.talk().session = session.to_str().ok().map(str::to_owned);
        }
        let kind = response.headers().get(CONTENT_TYPE);
        let kind = kind.and_then(|kind| kind.to_str().ok()).unwrap_or_default();
        if !kind.starts_with("text/event-stream") {
            let body = whole(&mut response).await?;
            return self.find(&body, id).unwrap_or(Err(no_answer()));
        }
        let mut events = Events::default();
        while let Some(bytes) = response.chunk().await.map_err(|_| no_answer())? {
            let read = events.read(&bytes);
            for event in read.map_err(|_| Problem::Other(TOO_BIG.into()))? {
                if let Some(answer) = self.find(&event, id) {
                    return answer;
                }
            }
        }
        let last = events.last().and_then(|event| self.find(&event, id));
        last.unwrap_or(Err(no_answer()))
    }

    fn find(&self, bytes: &[u8], wanted: u64) -> Option<Result<Value, Problem>> {
        let mut answer = None;
        for heard in Heard::all(bytes) {
            match heard {
                Heard::Answer { id, result } if id.is_none_or(|id| id == wanted) => {
                    answer = Some(result.map_err(Problem::Refused));
                }
                Heard::Request { id, method } => self.later(wire::reply(&id, &method)),
                Heard::Notice { method } if method == TOOLS_CHANGED => {
                    self.0.tools_changed.notify_one();
                }
                Heard::Answer { .. } | Heard::Notice { .. } => {}
            }
        }
        answer
    }

    fn later(&self, message: Value) {
        if let Ok(runtime) = Handle::try_current() {
            let address = self.clone();
            runtime.spawn(async move { address.send_away(message).await });
        }
    }

    async fn problem(&self, mut response: Response) -> Problem {
        let status = response.status();
        if status.is_redirection() {
            let place = response.headers().get(LOCATION);
            let place = place.and_then(|place| place.to_str().ok());
            let place = place.map(|place| format!(" to {place}"));
            let place = place.unwrap_or_default();
            return Problem::Other(format!("The address has moved{place}."));
        }
        if matches!(status, StatusCode::UNAUTHORIZED | StatusCode::FORBIDDEN) {
            let with_key = self.0.headers.contains_key(AUTHORIZATION);
            return Problem::NotAllowed { with_key };
        }
        if status == StatusCode::NOT_FOUND && self.talk().session.is_some() {
            return Problem::NewTalkNeeded;
        }
        let body = whole(&mut response).await.unwrap_or_default();
        let refusal = Heard::all(&body).into_iter().find_map(|heard| match heard {
            Heard::Answer { result, .. } => result.err(),
            Heard::Request { .. } | Heard::Notice { .. } => None,
        });
        refusal.map_or(Problem::Status(status.as_u16()), Problem::Refused)
    }
}

impl Talk {
    fn on(&self, mut request: RequestBuilder) -> RequestBuilder {
        if let Some(session) = &self.session {
            request = request.header(SESSION, session);
        }
        if let Some(version) = &self.version {
            request = request.header(VERSION, version);
        }
        request
    }

    fn ends_with_the_connection(&self) -> bool {
        self.version.as_ref().is_none_or(|known| known == MODERN)
    }
}

impl Drop for Inside {
    fn drop(&mut self) {
        let talk = self.talk.get_mut().unwrap_or_else(PoisonError::into_inner);
        if let (Some(_), Ok(runtime)) = (&talk.session, Handle::try_current()) {
            let request = self.http.delete(self.url.clone());
            let request = talk.on(request.headers(self.headers.clone()));
            runtime.spawn(async move { timeout(JUST_TOLD, request.send()).await.is_ok() });
        }
    }
}

struct Waiting<'a> {
    address: &'a Address,
    id: u64,
    over: bool,
}

impl Drop for Waiting<'_> {
    fn drop(&mut self) {
        if !self.over {
            self.address.later(wire::cancelled(self.id));
        }
    }
}

fn no_answer() -> Problem {
    Problem::Other(NO_ANSWER.into())
}

async fn whole(response: &mut Response) -> Result<Vec<u8>, Problem> {
    let mut body = Vec::new();
    while let Some(bytes) = response.chunk().await.map_err(|_| no_answer())? {
        body.extend_from_slice(&bytes);
        if body.len() > BIGGEST_ANSWER {
            return Err(Problem::Other(TOO_BIG.into()));
        }
    }
    Ok(body)
}
