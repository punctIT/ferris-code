mod answer;
mod models;
mod wire;

use common::{LimitOf, Sight};
use reqwest::Client;
use serde_json::json;

use crate::provider::apis::chat_completions::answer::written_calls::Written;
use crate::provider::transport::http::{self, with_key};
use crate::provider::{Answer, Endpoint, Failure, Heard, Question, RemoteModel, Thought};

const STRICT_FAMILIES: [&str; 2] = ["stral", "xtral"];
const MOST_PICTURES: usize = 4;

pub(super) use answer::stream::{Keep, Reader};
pub(in crate::provider) use answer::thoughts::{efforts_of_local, of_local as thinking_of_local};
pub(super) use models::Known;
pub(super) use wire::Request;

pub(in crate::provider) async fn local_models(
    http: &Client,
    endpoint: &Endpoint,
) -> Result<Vec<RemoteModel>, Failure> {
    let known = Known {
        thinking: answer::thoughts::of_local,
        efforts: answer::thoughts::efforts_of_local,
        sight: |_| Sight::Unknown,
    };
    models(http, endpoint, known).await
}

pub(super) async fn models(
    http: &Client,
    endpoint: &Endpoint,
    known: Known,
) -> Result<Vec<RemoteModel>, Failure> {
    let request = http.get(endpoint.url("models"));
    let body = http::body(with_key(request, endpoint)).await?;
    models::read(&body, known)
}

pub(in crate::provider) async fn ask_local(
    http: &Client,
    endpoint: &Endpoint,
    question: Question<'_>,
    hear: &mut (dyn FnMut(Heard) + Send),
) -> Result<Answer, Failure> {
    let mut request = Request::new(question, MOST_PICTURES);
    request.join_questions();
    if takes_strict_turns(question.model) {
        request.take_turns();
    }
    let how = match question.thought {
        Some(Thought::Usual) => Some((json!({ "enable_thinking": true }), None)),
        Some(Thought::At(effort)) => {
            let effort = effort.name();
            Some((json!({ "reasoning_effort": effort }), Some(effort)))
        }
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

fn takes_strict_turns(model: &str) -> bool {
    let model = model.to_lowercase();
    STRICT_FAMILIES.iter().any(|family| model.contains(family))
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::provider::ChatMessage;

    #[test]
    fn questions_in_a_row_become_one() {
        let said = |text: &str| ChatMessage::user(text);
        let result = ChatMessage::Tool {
            call: "1".into(),
            content: "a.txt".into(),
            failed: false,
            pictures: Vec::new(),
        };
        let talk = [said("One"), said("Two"), result, said("Three")];
        let mut request = Request::new(Question::plain("m", &talk), MOST_PICTURES);
        request.join_questions();
        assert_eq!(request.messages.len(), 3);
        assert_eq!(request.messages[0]["content"], "One\n\nTwo");
        request.take_turns();
        let roles = request.messages.iter().map(|m| m["role"].as_str());
        let roles: Vec<_> = roles.flatten().collect();
        assert_eq!(roles, ["user", "tool", "assistant", "user"]);
    }

    #[test]
    fn only_some_families_need_strict_turns() {
        assert!(takes_strict_turns("mistralai/Ministral-3-8B"));
        assert!(takes_strict_turns("mixtral-8x7b"));
        assert!(!takes_strict_turns("qwen2.5-coder-7b"));
    }
}
