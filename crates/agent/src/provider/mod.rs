mod chat_completions;
mod claude;
mod endpoint;
mod events;
mod failure;
mod gemini;
mod groq;
mod http;
mod limits;
mod message;
mod problem;
mod responses;

use std::borrow::Cow;
use std::time::Duration;

use common::{Limit, Thinking};
use reqwest::Client;
use reqwest::redirect::Policy;
use serde_json::Value;

pub(crate) use endpoint::is_safe;
pub use endpoint::{Api, Endpoint, Key};
pub use failure::Failure;
pub use message::{Call, ChatMessage, Original};

const CONNECT: Duration = Duration::from_secs(10);
const SILENCE: Duration = Duration::from_secs(300);

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RemoteModel {
    pub id: String,
    pub name: Option<String>,
    pub context_window: Option<u32>,
    pub longest_answer: Option<u32>,
    pub thinking: Thinking,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ToolSpec {
    pub name: Cow<'static, str>,
    pub description: Cow<'static, str>,
    pub parameters: Value,
}

#[derive(Debug, Clone, Copy)]
pub struct Question<'a> {
    pub model: &'a str,
    pub messages: &'a [ChatMessage],
    pub tools: &'a [ToolSpec],
    pub longest_answer: Option<u32>,
    pub thought: Option<Thought>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Thought {
    Usual,
    Brief,
    Off,
}

impl Thought {
    fn effort(self) -> &'static str {
        match self {
            Self::Usual => "medium",
            Self::Brief => "low",
            Self::Off => "none",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Heard {
    Started { limits: Vec<Limit> },
    Text(String),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Usage {
    pub sent: u32,
    pub reused: u32,
    pub answered: u32,
}

impl Usage {
    pub fn total(self) -> u32 {
        self.sent.saturating_add(self.answered)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Answer {
    pub content: String,
    pub calls: Vec<Call>,
    pub original: Option<Original>,
    pub usage: Option<Usage>,
    pub cut_short: bool,
}

#[derive(Clone)]
pub struct Provider {
    http: Client,
}

impl Provider {
    pub fn new() -> Result<Self, reqwest::Error> {
        let http = Client::builder()
            .user_agent(concat!("rust-code/", env!("CARGO_PKG_VERSION")))
            .connect_timeout(CONNECT)
            .read_timeout(SILENCE)
            .redirect(Policy::none())
            .build()?;
        Ok(Self { http })
    }

    pub(crate) fn http(&self) -> &Client {
        &self.http
    }

    pub async fn models(&self, endpoint: &Endpoint) -> Result<Vec<RemoteModel>, Failure> {
        endpoint.check()?;
        match endpoint.api {
            Api::ChatCompletions => chat_completions::local_models(&self.http, endpoint).await,
            Api::Groq => groq::models(&self.http, endpoint).await,
            Api::Responses => responses::models(&self.http, endpoint).await,
            Api::Claude => claude::models(&self.http, endpoint).await,
            Api::Gemini => gemini::models(&self.http, endpoint).await,
        }
    }

    pub async fn ask(
        &self,
        endpoint: &Endpoint,
        question: Question<'_>,
        hear: &mut (dyn FnMut(Heard) + Send),
    ) -> Result<Answer, Failure> {
        endpoint.check()?;
        match endpoint.api {
            Api::ChatCompletions => {
                chat_completions::ask_local(&self.http, endpoint, question, hear).await
            }
            Api::Groq => groq::ask(&self.http, endpoint, question, hear).await,
            Api::Responses => responses::ask(&self.http, endpoint, question, hear).await,
            Api::Claude => claude::ask(&self.http, endpoint, question, hear).await,
            Api::Gemini => gemini::ask(&self.http, endpoint, question, hear).await,
        }
    }
}
