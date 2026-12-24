mod drawing;
mod models;
mod stream;
mod talk;

use std::sync::atomic::{AtomicBool, Ordering};

use common::LimitOf;
use reqwest::Client;

use crate::provider::apis::responses::stream::Reader;
use crate::provider::transport::http::{self, with_key};
use crate::provider::{Answer, Endpoint, Failure, Heard, Question, RemoteModel};

pub(in crate::provider) use drawing::draw;

static KEEPS_THOUGHTS: AtomicBool = AtomicBool::new(false);

pub(in crate::provider) async fn models(
    http: &Client,
    endpoint: &Endpoint,
) -> Result<Vec<RemoteModel>, Failure> {
    let request = http.get(endpoint.url("models"));
    models::read(&http::body(with_key(request, endpoint)).await?)
}

pub(in crate::provider) async fn ask(
    http: &Client,
    endpoint: &Endpoint,
    question: Question<'_>,
    hear: &mut (dyn FnMut(Heard) + Send),
) -> Result<Answer, Failure> {
    let send = |tells_thoughts: bool| {
        let request = http.post(endpoint.url("responses"));
        let request = request.json(&talk::request(&question, tells_thoughts));
        http::send(with_key(request, endpoint))
    };
    let tells_thoughts = !KEEPS_THOUGHTS.load(Ordering::Relaxed);
    let response = match send(tells_thoughts).await {
        Err(Failure::Refused(why)) if tells_thoughts && why.contains("summar") => {
            KEEPS_THOUGHTS.store(true, Ordering::Relaxed);
            send(false).await?
        }
        response => response?,
    };
    let mut reader = Reader::default();
    http::listen(response, LimitOf::RequestsPerMinute, &mut reader, hear).await?;
    reader.answer(question.model)
}
