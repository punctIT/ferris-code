use common::Thinking;
use reqwest::Client;

use crate::provider::chat_completions::{self, Request};
use crate::provider::{Answer, Endpoint, Failure, Heard, Question, RemoteModel, Thought};

const OPTIONAL: &str = "qwen/qwen3.8";
const REDUCIBLE: [&str; 2] = ["openai/gpt-oss", "meta-models/muse-spark"];
const ALWAYS: &str = "minimaxai/minimax-m2";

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
    match question.thought {
        Some(Thought::Usual) => {
            request.reasoning_effort = Some("medium");
            request.reasoning_format = Some("parsed");
        }
        Some(Thought::Brief) => request.reasoning_effort = Some("low"),
        Some(Thought::Off) => request.reasoning_effort = Some("none"),
        None => {}
    }
    chat_completions::send(http, endpoint, request, hear).await
}

fn thinking(id: &str) -> Thinking {
    if id.starts_with(OPTIONAL) {
        Thinking::Optional
    } else if REDUCIBLE.iter().any(|family| id.starts_with(family)) {
        Thinking::Reducible
    } else if id.starts_with(ALWAYS) {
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
        assert_eq!(thinking("openai/gpt-oss-120b"), Thinking::Reducible);
        assert_eq!(thinking("minimaxai/minimax-m2.7"), Thinking::Always);
        assert_eq!(thinking("llama-3.3-70b-versatile"), Thinking::Never);
    }
}
