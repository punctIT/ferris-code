mod models;

use common::LimitOf;
use reqwest::Client;
use serde_json::{Value, json};

use crate::provider::apis::chat_completions::{Keep, Reader, Request};
use crate::provider::transport::http::{self, with_key};
use crate::provider::{
    Answer, ChatMessage, Endpoint, Failure, Heard, Original, Question, RemoteModel, Thought,
};

const MOST_PICTURES: usize = 8;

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
    let request = http.post(endpoint.url("chat/completions"));
    let request = request.json(&request_of(question));
    let response = http::send(with_key(request, endpoint)).await?;
    let mut reader = Reader::keeping(Keep::Words);
    http::listen(response, LimitOf::RequestsPerDay, &mut reader, hear).await?;
    reader.answer(question.model)
}

fn request_of(question: Question<'_>) -> Request<'_> {
    let mut request = Request::new(question, MOST_PICTURES);
    match question.thought {
        Some(Thought::Off) => request.set("thinking", json!({ "type": "disabled" })),
        Some(thought) => {
            request.set("thinking", json!({ "type": "enabled" }));
            if let Thought::At(effort) = thought {
                request.reasoning_effort = Some(effort.name());
            }
        }
        None => {}
    }
    request.each_answer(question.messages, |answer, known| {
        answer["reasoning_content"] = thoughts(known, question.model);
    });
    request.leave_out_blanks();
    request
}

fn thoughts(known: &ChatMessage, model: &str) -> Value {
    let original = known.original().filter(|original| original.model == model);
    let words = original.and_then(Original::words);
    words.unwrap_or_default().into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_answer_goes_back_with_its_thoughts() {
        let answer = |content: &str, model: &str| ChatMessage::Assistant {
            content: content.into(),
            calls: Vec::new(),
            original: Some(Original::of_words(model, "Hm".into())),
        };
        let talk = [
            ChatMessage::user("Hi"),
            answer("Hello", "deepseek-flash"),
            answer("From another", "other"),
            ChatMessage::user("Go on"),
        ];
        let mut question = Question::plain("deepseek-flash", &talk);
        question.thought = Some(Thought::Usual);
        let sent = serde_json::to_value(request_of(question)).unwrap();
        assert_eq!(sent["messages"][1]["reasoning_content"], "Hm");
        assert_eq!(sent["messages"][2]["reasoning_content"], "");
        assert!(sent["messages"][3]["reasoning_content"].is_null());
        assert_eq!(sent["thinking"], json!({ "type": "enabled" }));
        question.thought = Some(Thought::Off);
        let sent = serde_json::to_value(request_of(question)).unwrap();
        assert_eq!(sent["thinking"]["type"], "disabled");
        assert!(sent["reasoning_effort"].is_null());
    }
}
