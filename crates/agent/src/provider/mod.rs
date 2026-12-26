mod apis;
mod failure;
mod message;
mod plan;
mod transport;

use std::borrow::Cow;
use std::sync::Arc;
use std::time::Duration;

use common::{Effort, Limit, Sight, Thinking};
use reqwest::Client;
use reqwest::redirect::Policy;
use serde_json::Value;

use crate::pictures::Album;
use crate::provider::apis::{
    chat_completions, claude, deepseek, gemini, groq, mistral, open_router, responses,
};
pub use failure::Failure;
pub use message::drawing::{Drawing, Wish};
pub(crate) use message::without_calls;
pub use message::{Call, ChatMessage, Original};
pub use plan::{Plan, PlanSite};
pub(crate) use transport::endpoint::is_safe;
pub use transport::endpoint::{Api, Endpoint, Key, is_near};
use transport::request_queue::{Line, Lines};

const CONNECT: Duration = Duration::from_secs(10);
const SILENCE: Duration = Duration::from_secs(300);

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RemoteModel {
    pub id: String,
    pub name: Option<String>,
    pub context_window: Option<u32>,
    pub longest_answer: Option<u32>,
    pub thinking: Thinking,
    pub efforts: Vec<Effort>,
    pub sight: Sight,
    pub draws: bool,
}

impl RemoteModel {
    pub fn named(id: &str) -> Self {
        Self {
            id: id.to_owned(),
            name: None,
            context_window: None,
            longest_answer: None,
            thinking: chat_completions::thinking_of_local(id),
            efforts: chat_completions::efforts_of_local(id),
            sight: Sight::Unknown,
            draws: false,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Abilities {
    pub uses_tools: bool,
    pub a_picture: Option<u32>,
}

impl Abilities {
    pub fn of(api: Api, model: &str) -> Self {
        match api {
            Api::Groq => groq::abilities(model),
            _ => Self {
                uses_tools: true,
                a_picture: None,
            },
        }
    }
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
    pub album: Option<&'a Album>,
}

#[cfg(test)]
impl<'a> Question<'a> {
    fn plain(model: &'a str, messages: &'a [ChatMessage]) -> Self {
        Self {
            model,
            messages,
            tools: &[],
            longest_answer: None,
            thought: None,
            album: None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Thought {
    Off,
    Usual,
    At(Effort),
}

impl Thought {
    fn effort(self) -> &'static str {
        match self {
            Self::Off => "none",
            Self::Usual => "medium",
            Self::At(effort) => effort.name(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Heard {
    Started { limits: Vec<Limit> },
    Thought(String),
    Text(String),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Usage {
    pub sent: u32,
    pub reused: u32,
    pub answered: u32,
}

const WORTH_REUSING: u32 = 2048;

impl Usage {
    pub fn is_worth_reusing(self) -> bool {
        self.sent >= WORTH_REUSING
    }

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
    pub not_reused: Option<String>,
    pub cut_short: bool,
}

#[derive(Clone)]
pub struct Provider {
    http: Client,
    lines: Lines,
    plan: Plan,
}

impl Provider {
    pub fn new() -> Result<Self, reqwest::Error> {
        let http = Client::builder()
            .user_agent(concat!("ferris-code/", env!("CARGO_PKG_VERSION")))
            .connect_timeout(CONNECT)
            .read_timeout(SILENCE)
            .redirect(Policy::none())
            .build()?;
        Ok(Self {
            http,
            lines: Lines::default(),
            plan: Plan::default(),
        })
    }

    pub fn with_plan(self, plan: Plan) -> Self {
        Self { plan, ..self }
    }

    pub(crate) fn line(&self, endpoint: &Endpoint, model: &str) -> Arc<Line> {
        self.lines.to(endpoint.address(), model)
    }

    pub fn http(&self) -> &Client {
        &self.http
    }

    pub async fn models(&self, endpoint: &Endpoint) -> Result<Vec<RemoteModel>, Failure> {
        endpoint.check()?;
        match endpoint.api {
            Api::ChatCompletions => chat_completions::local_models(&self.http, endpoint).await,
            Api::Groq => groq::models(&self.http, endpoint).await,
            Api::Responses => responses::models(&self.http, endpoint).await,
            Api::ChatGpt => self.models_of_plan(endpoint).await,
            Api::Claude => claude::models(&self.http, endpoint).await,
            Api::Gemini => gemini::models(&self.http, endpoint).await,
            Api::Mistral => mistral::models(&self.http, endpoint).await,
            Api::DeepSeek => deepseek::models(&self.http, endpoint).await,
            Api::OpenRouter => open_router::models(&self.http, endpoint).await,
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
            Api::ChatGpt => self.ask_on_plan(endpoint, question, hear).await,
            Api::Claude => claude::ask(&self.http, endpoint, question, hear).await,
            Api::Gemini => gemini::ask(&self.http, endpoint, question, hear).await,
            Api::Mistral => mistral::ask(&self.http, endpoint, question, hear).await,
            Api::DeepSeek => deepseek::ask(&self.http, endpoint, question, hear).await,
            Api::OpenRouter => open_router::ask(&self.http, endpoint, question, hear).await,
        }
    }

    async fn models_of_plan(&self, endpoint: &Endpoint) -> Result<Vec<RemoteModel>, Failure> {
        let mut here = self.plan.endpoint(&self.http, endpoint).await?;
        let mut models = responses::models_of_plan(&self.http, &here).await;
        if matches!(models, Err(Failure::KeyRejected)) {
            here = self.plan.renewed(&self.http, here).await?;
            models = responses::models_of_plan(&self.http, &here).await;
        }
        models.map_err(|failure| self.plan.explained(failure))
    }

    async fn ask_on_plan(
        &self,
        endpoint: &Endpoint,
        question: Question<'_>,
        hear: &mut (dyn FnMut(Heard) + Send),
    ) -> Result<Answer, Failure> {
        let mut here = self.plan.endpoint(&self.http, endpoint).await?;
        let mut answer = responses::ask(&self.http, &here, question, hear).await;
        if matches!(answer, Err(Failure::KeyRejected)) {
            here = self.plan.renewed(&self.http, here).await?;
            answer = responses::ask(&self.http, &here, question, hear).await;
        }
        answer.map_err(|failure| self.plan.explained(failure))
    }

    pub async fn draw(&self, endpoint: &Endpoint, wish: Wish<'_>) -> Result<Drawing, Failure> {
        endpoint.check()?;
        match endpoint.api {
            Api::Responses => responses::draw(&self.http, endpoint, wish).await,
            Api::Gemini => gemini::draw(&self.http, endpoint, wish).await,
            Api::OpenRouter => open_router::draw(&self.http, endpoint, wish).await,
            _ => Err(Failure::Refused("This provider makes no pictures.".into())),
        }
    }
}
