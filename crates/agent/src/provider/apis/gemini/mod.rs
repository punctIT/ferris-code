mod drawing;
mod models;

use common::LimitOf;
use reqwest::Client;
use serde_json::{Value, json};

use crate::provider::apis::chat_completions::{Reader, Request};
use crate::provider::transport::http::{self, with_key};
use crate::provider::{
    Answer, ChatMessage, Endpoint, Failure, Heard, Question, RemoteModel, Thought,
};

pub(in crate::provider) use drawing::draw;

const MOST_MODELS: &str = "models?pageSize=1000";
const MOST_PICTURES: usize = 50;
const WITHOUT_SIGNATURE: &str = "skip_thought_signature_validator";

pub(in crate::provider) async fn models(
    http: &Client,
    endpoint: &Endpoint,
) -> Result<Vec<RemoteModel>, Failure> {
    let mut request = http.get(endpoint.url(MOST_MODELS));
    if let Some(key) = &endpoint.key {
        request = request.header("x-goog-api-key", key.reveal());
    }
    models::read(&http::body(request).await?)
}

pub(in crate::provider) async fn ask(
    http: &Client,
    endpoint: &Endpoint,
    question: Question<'_>,
    hear: &mut (dyn FnMut(Heard) + Send),
) -> Result<Answer, Failure> {
    let request = http
        .post(endpoint.url("openai/chat/completions"))
        .json(&request(question));
    let response = http::send(with_key(request, endpoint)).await?;
    let mut reader = Reader::default();
    http::listen(response, LimitOf::RequestsPerMinute, &mut reader, hear).await?;
    reader.answer(question.model)
}

fn request(question: Question<'_>) -> Request<'_> {
    let mut request = Request::new(question, MOST_PICTURES);
    request.reasoning_effort = question.thought.map(Thought::effort);
    let written = request.messages.iter_mut();
    let written = written.filter_map(|message| message.get_mut("tool_calls")?.as_array_mut());
    let steps = question.messages.iter().filter(|m| !m.calls().is_empty());
    for (calls, message) in written.zip(steps) {
        sign(calls, message, question.model);
    }
    request.leave_out_blanks();
    request
}

fn sign(calls: &mut [Value], message: &ChatMessage, model: &str) {
    let original = message.original();
    if let Some(original) = original.filter(|original| original.model == model) {
        for (call, extra) in calls.iter_mut().zip(&original.blocks) {
            if !extra.is_null() {
                call["extra_content"] = extra.clone();
            }
        }
    } else if let Some(first) = calls.first_mut() {
        first["extra_content"] = json!({ "google": { "thought_signature": WITHOUT_SIGNATURE } });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::provider::{Call, Original};

    const MODEL: &str = "gemini-4-neon";

    fn step(original: Option<Original>) -> ChatMessage {
        let call = |id: &str| Call {
            id: id.into(),
            name: "read_file".into(),
            arguments: "{}".into(),
        };
        ChatMessage::Assistant {
            content: String::new(),
            calls: vec![call("a"), call("b")],
            original,
        }
    }

    fn signatures(message: ChatMessage) -> Vec<Value> {
        let talk = [ChatMessage::user("Look"), message];
        let request = request(Question::plain(MODEL, &talk));
        let calls = request.messages[1]["tool_calls"].as_array().unwrap().iter();
        calls
            .map(|call| call["extra_content"]["google"]["thought_signature"].clone())
            .collect()
    }

    #[test]
    fn calls_go_back_with_the_signature_they_came_with() {
        let signed = |model: &str| {
            step(Some(Original {
                model: model.into(),
                follows: 0,
                blocks: vec![
                    json!({ "google": { "thought_signature": "sig" } }),
                    Value::Null,
                ],
            }))
        };
        assert_eq!(signatures(signed(MODEL)), [json!("sig"), Value::Null]);
        let unsigned = [json!(WITHOUT_SIGNATURE), Value::Null];
        assert_eq!(signatures(signed("gemini-helium")), unsigned);
        assert_eq!(signatures(step(None)), unsigned);
    }

    #[test]
    fn blank_answers_are_left_out() {
        let talk = [
            ChatMessage::user("Hi"),
            ChatMessage::assistant(" "),
            ChatMessage::user("Hello?"),
        ];
        let request = request(Question::plain(MODEL, &talk));
        assert_eq!(request.messages.len(), 2);
    }
}
