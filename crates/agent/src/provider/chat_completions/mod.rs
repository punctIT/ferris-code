mod models;
mod stream;
mod thoughts;
mod wire;
mod written;

use common::{LimitOf, Thinking};
use reqwest::Client;
use serde_json::json;

use crate::provider::chat_completions::written::Written;
use crate::provider::http::{self, with_key};
use crate::provider::{Answer, Endpoint, Failure, Heard, Question, RemoteModel, Thought};

pub(super) use stream::Reader;
pub(super) use wire::Request;

pub(super) async fn local_models(
    http: &Client,
    endpoint: &Endpoint,
) -> Result<Vec<RemoteModel>, Failure> {
    models(http, endpoint, thoughts::of_local).await
}

pub(super) async fn models(
    http: &Client,
    endpoint: &Endpoint,
    thinking: fn(&str) -> Thinking,
) -> Result<Vec<RemoteModel>, Failure> {
    let request = http.get(endpoint.url("models"));
    models::read(&http::body(with_key(request, endpoint)).await?, thinking)
}

pub(super) async fn ask_local(
    http: &Client,
    endpoint: &Endpoint,
    question: Question<'_>,
    hear: &mut (dyn FnMut(Heard) + Send),
) -> Result<Answer, Failure> {
    let mut request = Request::new(question);
    let how = match question.thought {
        Some(Thought::Usual) => Some((json!({ "enable_thinking": true }), None)),
        Some(Thought::Brief) => Some((json!({ "reasoning_effort": "low" }), Some("low"))),
        Some(Thought::Off) => Some((json!({ "enable_thinking": false }), Some("none"))),
        None => None,
    };
    if let Some((template, effort)) = how {
        request.chat_template_kwargs = Some(template);
        request.reasoning_effort = effort;
    }
    let written = Written::new(question.tools, question.messages);
    let reader = Reader::minding(written);
    listen(http, endpoint, request, reader, hear).await
}

pub(super) async fn send(
    http: &Client,
    endpoint: &Endpoint,
    request: Request<'_>,
    hear: &mut (dyn FnMut(Heard) + Send),
) -> Result<Answer, Failure> {
    listen(http, endpoint, request, Reader::default(), hear).await
}

async fn listen(
    http: &Client,
    endpoint: &Endpoint,
    request: Request<'_>,
    mut reader: Reader<'_>,
    hear: &mut (dyn FnMut(Heard) + Send),
) -> Result<Answer, Failure> {
    let post = http.post(endpoint.url("chat/completions")).json(&request);
    let response = http::send(with_key(post, endpoint)).await?;
    http::listen(response, LimitOf::RequestsPerDay, &mut reader, hear).await?;
    let heard = reader.heard();
    let answer = reader.answer(request.model)?;
    let last = &answer.content[heard..];
    if !last.is_empty() {
        hear(Heard::Text(last.to_owned()));
    }
    Ok(answer)
}
