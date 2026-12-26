mod drawing;
mod models;
mod plan_models;
mod reuse;
mod stream;
mod talk;

use std::collections::BTreeMap;
use std::sync::{Mutex, PoisonError};

use common::LimitOf;
use reqwest::Client;

use crate::provider::apis::responses::reuse::Reuse;
use crate::provider::apis::responses::stream::Reader;
use crate::provider::message::conversation_mark::mark_of;
use crate::provider::transport::http::{self, with_key};
use crate::provider::{Answer, Api, Endpoint, Failure, Heard, Question, RemoteModel};

pub(in crate::provider) use drawing::draw;

const ONLY_MARKED: &str = ", the site doesn't want to be asked for more";

static REFUSED: Mutex<BTreeMap<(String, String), Manner>> = Mutex::new(BTreeMap::new());

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
struct Manner {
    thoughts: Thoughts,
    reuse: Reuse,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
enum Thoughts {
    #[default]
    Told,
    Kept,
    NotAsked,
}

impl Manner {
    fn less(self, why: &str, model: &str, on_plan: bool) -> Option<Self> {
        if let Some(thoughts) = self.thoughts.less(why, on_plan) {
            return Some(Self { thoughts, ..self });
        }
        let is_about_reuse = why.contains(reuse::MARK) || self.reuse.asks_of(model);
        let reuse = self.reuse.less(why).filter(|_| is_about_reuse)?;
        Some(Self { reuse, ..self })
    }
}

impl Thoughts {
    fn less(self, why: &str, on_plan: bool) -> Option<Self> {
        match self {
            Self::Told if why.contains("summar") => Some(Self::Kept),
            Self::Told | Self::Kept if on_plan && why.contains("reasoning") => Some(Self::NotAsked),
            _ => None,
        }
    }
}

pub(in crate::provider) async fn models(
    http: &Client,
    endpoint: &Endpoint,
) -> Result<Vec<RemoteModel>, Failure> {
    let request = http.get(endpoint.url("models"));
    models::read(&http::body(with_key(request, endpoint)).await?)
}

pub(in crate::provider) async fn models_of_plan(
    http: &Client,
    endpoint: &Endpoint,
) -> Result<Vec<RemoteModel>, Failure> {
    endpoint.check()?;
    let request = http.get(endpoint.url("models"));
    plan_models::read(&http::body(with_key(request, endpoint)).await?)
}

pub(in crate::provider) async fn ask(
    http: &Client,
    endpoint: &Endpoint,
    question: Question<'_>,
    hear: &mut (dyn FnMut(Heard) + Send),
) -> Result<Answer, Failure> {
    endpoint.check()?;
    let refused = || REFUSED.lock().unwrap_or_else(PoisonError::into_inner);
    let whose = (endpoint.address().to_owned(), question.model.to_owned());
    let mut manner = refused().get(&whose).copied().unwrap_or_default();
    let mut learned = false;
    let response = loop {
        let request = http.post(endpoint.url("responses"));
        let request = request.json(&talk::request(&question, manner));
        let why = match http::send(with_key(request, endpoint)).await {
            Err(Failure::Refused(why)) => why,
            response => break response?,
        };
        let on_plan = endpoint.api == Api::ChatGpt;
        let less = manner.less(&why, question.model, on_plan);
        manner = less.ok_or(Failure::Refused(why))?;
        learned = true;
    };
    if learned {
        refused().insert(whose, manner);
    }
    let mut reader = Reader::default();
    http::listen(response, LimitOf::RequestsPerMinute, &mut reader, hear).await?;
    let response = reader.id();
    let mut answer = reader.answer(question.model)?;
    if manner.reuse != Reuse::Asked
        && let Some(why) = &mut answer.not_reused
    {
        why.push_str(ONLY_MARKED);
    }
    if let Some(response) = response {
        reuse::remember(mark_of(question.messages), response);
    }
    Ok(answer)
}
