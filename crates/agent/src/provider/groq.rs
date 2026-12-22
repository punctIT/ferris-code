use common::Thinking;
use reqwest::Client;

use crate::provider::chat_completions::{self, Request};
use crate::provider::{Answer, Endpoint, Failure, Heard, Question, RemoteModel};

const OPTIONAL: &str = "qwen/qwen3.8";
const ALWAYS: [&str; 3] = [
    "openai/gpt-oss",
    "minimaxai/minimax-m2",
    "meta-models/muse-spark",
];

pub(super) async fn models(
    http: &Client,
    endpoint: &Endpoint,
) -> Result<Vec<RemoteModel>, Failure> {
    chat_completions::models(http, endpoint, thinking).await
}

pub(super) async fn ask(
    http: &Client,
    endpoint: &Endpoint,
    question: Question<'_>,
    hear: &mut (dyn FnMut(Heard) + Send),
) -> Result<Answer, Failure> {
    let mut request = Request::new(question);
    match question.thinking {
        Some(true) => {
            request.reasoning_effort = Some("medium");
            request.reasoning_format = Some("parsed");
        }
        Some(false) => request.reasoning_effort = Some("none"),
        None => {}
    }
    chat_completions::send(http, endpoint, request, hear).await
}

fn thinking(id: &str) -> Thinking {
    if id.starts_with(OPTIONAL) {
        Thinking::Optional
    } else if ALWAYS.iter().any(|family| id.starts_with(family)) {
        Thinking::Always
    } else {
        Thinking::Never
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_knows_which_models_think() {
        assert_eq!(thinking("qwen/qwen3.8-27b"), Thinking::Optional);
        assert_eq!(thinking("openai/gpt-oss-120b"), Thinking::Always);
        assert_eq!(thinking("llama-3.3-70b-versatile"), Thinking::Never);
    }
}
