mod models;

use reqwest::Client;

use crate::provider::apis::chat_completions::{self, Known, Request};
use crate::provider::apis::groq::models::{efforts, sight, thinking};
use crate::provider::{Answer, Endpoint, Failure, Heard, Question, RemoteModel, Thought};

pub(in crate::provider) use crate::provider::apis::groq::models::abilities;

const OPTIONAL: &str = "qwen/qwen3.8";
const MOST_PICTURES: usize = 3;
pub(in crate::provider) async fn models(
    http: &Client,
    endpoint: &Endpoint,
) -> Result<Vec<RemoteModel>, Failure> {
    let known = Known {
        thinking,
        efforts,
        sight,
    };
    chat_completions::models(http, endpoint, known).await
}

pub(in crate::provider) async fn ask(
    http: &Client,
    endpoint: &Endpoint,
    question: Question<'_>,
    hear: &mut (dyn FnMut(Heard) + Send),
) -> Result<Answer, Failure> {
    let mut request = Request::new(question, MOST_PICTURES);
    request.reasoning_effort = question.thought.map(Thought::effort);
    let thinks = question
        .thought
        .is_some_and(|thought| thought != Thought::Off);
    if thinks && question.model.starts_with(OPTIONAL) {
        request.reasoning_format = Some("parsed");
    }
    chat_completions::send(http, endpoint, request, hear).await
}
