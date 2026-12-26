mod models;

use common::LimitOf;
use reqwest::Client;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

use crate::provider::apis::chat_completions::{Keep, Reader, Request};
use crate::provider::message::conversation_mark::mark_of;
use crate::provider::transport::http::{self, with_key};
use crate::provider::{
    Answer, ChatMessage, Endpoint, Failure, Heard, Original, Question, RemoteModel, Thought,
};

const MOST_PICTURES: usize = 8;
const LENGTH_OF_AN_ID: usize = 9;
const LETTERS: &[u8; 62] = b"0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz";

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
    request.stream_options = None;
    request.set("prompt_cache_key", mark_of(question.messages).into());
    request.reasoning_effort = question.thought.map(|thought| match thought {
        Thought::Usual => "high",
        other => other.effort(),
    });
    request.each_answer(question.messages, |answer, known| {
        let original = known.original().filter(|of| of.model == question.model);
        if let Some(words) = original.and_then(Original::words) {
            answer["content"] = with_thoughts(words, known);
        }
    });
    request.leave_out_blanks();
    for message in &mut request.messages {
        shorten_ids(message);
    }
    request.join_questions();
    request.take_turns();
    request
}

fn with_thoughts(words: &str, known: &ChatMessage) -> Value {
    let text = |text: &str| json!({ "type": "text", "text": text });
    let mut parts = vec![json!({ "type": "thinking", "thinking": [text(words)] })];
    if !known.content().is_empty() {
        parts.push(text(known.content()));
    }
    parts.into()
}

fn shorten_ids(message: &mut Value) {
    let shorten = |id: &mut Value| {
        if let Some(known) = id.as_str() {
            *id = short_id(known).into();
        }
    };
    if let Some(id) = message.get_mut("tool_call_id") {
        shorten(id);
    }
    let calls = message.get_mut("tool_calls").and_then(Value::as_array_mut);
    for call in calls.into_iter().flatten() {
        shorten(&mut call["id"]);
    }
}

fn short_id(id: &str) -> String {
    if id.len() == LENGTH_OF_AN_ID && id.bytes().all(|b| b.is_ascii_alphanumeric()) {
        return id.to_owned();
    }
    let mark = Sha256::digest(id.as_bytes());
    let letters = mark.iter().take(LENGTH_OF_AN_ID);
    letters
        .map(|byte| char::from(LETTERS[usize::from(*byte) % LETTERS.len()]))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::provider::Call;

    #[test]
    fn calls_from_other_providers_get_ids_it_takes() {
        assert_eq!(short_id("AbC123xyZ"), "AbC123xyZ");
        let short = short_id("call_1f_0");
        assert!(short.len() == 9 && short.bytes().all(|b| b.is_ascii_alphanumeric()));
        assert_eq!(short, short_id("call_1f_0"));
        assert_ne!(short, short_id("call_1f_1"));
    }

    #[test]
    fn a_question_after_a_tool_gets_an_answer_between() {
        let call = Call {
            id: "call_1f_0".into(),
            name: "list_files".into(),
            arguments: "{}".into(),
        };
        let talk = [
            ChatMessage::user("Look"),
            ChatMessage::Assistant {
                content: String::new(),
                calls: vec![call],
                original: Some(Original::of_words("mistral-small-2603", "Hm".into())),
            },
            ChatMessage::Tool {
                call: "call_1f_0".into(),
                content: "a.txt".into(),
                failed: false,
                pictures: Vec::new(),
            },
            ChatMessage::user("Stop there"),
            ChatMessage::assistant(" "),
        ];
        let mut question = Question::plain("mistral-small-2603", &talk);
        question.thought = Some(Thought::Usual);
        let sent = serde_json::to_value(request_of(question)).unwrap();
        let roles = sent["messages"].as_array().unwrap().iter();
        let roles: Vec<_> = roles.map(|m| m["role"].as_str().unwrap()).collect();
        assert_eq!(roles, ["user", "assistant", "tool", "assistant", "user"]);
        assert_eq!(sent["prompt_cache_key"], mark_of(&talk));
        let id = &sent["messages"][1]["tool_calls"][0]["id"];
        assert_eq!(*id, short_id("call_1f_0"));
        assert_eq!(sent["messages"][2]["tool_call_id"], *id);
        assert_eq!(sent["reasoning_effort"], "high");
        assert!(sent["stream_options"].is_null());
        let thoughts =
            json!([{ "type": "thinking", "thinking": [{ "type": "text", "text": "Hm" }] }]);
        assert_eq!(sent["messages"][1]["content"], thoughts);
    }
}
