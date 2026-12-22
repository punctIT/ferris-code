mod models;
mod stream;
mod talk;

use common::LimitOf;
use reqwest::Client;

use crate::provider::http::{self, with_key};
use crate::provider::responses::stream::Reader;
use crate::provider::{Answer, Endpoint, Failure, Heard, Question, RemoteModel};

pub(super) async fn models(
    http: &Client,
    endpoint: &Endpoint,
) -> Result<Vec<RemoteModel>, Failure> {
    let request = http.get(endpoint.url("models"));
    models::read(&http::body(with_key(request, endpoint)).await?)
}

pub(super) async fn ask(
    http: &Client,
    endpoint: &Endpoint,
    question: Question<'_>,
    hear: &mut (dyn FnMut(Heard) + Send),
) -> Result<Answer, Failure> {
    let request = http
        .post(endpoint.url("responses"))
        .json(&talk::request(&question));
    let response = http::send(with_key(request, endpoint)).await?;
    let mut reader = Reader::default();
    http::listen(response, LimitOf::RequestsPerMinute, &mut reader, hear).await?;
    reader.answer(question.model)
}
