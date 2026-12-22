mod models;
mod stream;
mod thoughts;
mod wire;

use common::{LimitOf, Thinking};
use reqwest::Client;
use serde_json::json;

use crate::provider::http::{self, with_key};
use crate::provider::{Answer, Endpoint, Failure, Heard, Question, RemoteModel};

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
    if let Some(on) = question.thinking {
        request.chat_template_kwargs = Some(json!({ "enable_thinking": on }));
        request.reasoning_effort = (!on).then_some("none");
    }
    send(http, endpoint, request, hear).await
}

pub(super) async fn send(
    http: &Client,
    endpoint: &Endpoint,
    request: Request<'_>,
    hear: &mut (dyn FnMut(Heard) + Send),
) -> Result<Answer, Failure> {
    let post = http.post(endpoint.url("chat/completions")).json(&request);
    let response = http::send(with_key(post, endpoint)).await?;
    let mut reader = Reader::default();
    http::listen(response, LimitOf::RequestsPerDay, &mut reader, hear).await?;
    reader.answer(request.model)
}
