mod drawing;
mod models;

use common::LimitOf;
use reqwest::Client;
use serde_json::json;

use crate::provider::apis::chat_completions::{Keep, Reader, Request};
use crate::provider::message::conversation_mark::mark_of;
use crate::provider::transport::http::{self, with_key};
use crate::provider::{Answer, Endpoint, Failure, Heard, Question, RemoteModel, Thought};

pub(in crate::provider) use drawing::draw;

const THAT_USE_TOOLS: &str = "models?limit=1000&output_modalities=text&supported_parameters=tools";
const THAT_DRAW: &str = "images/models";
const MOST_PICTURES: usize = 20;
const LONGEST_ANSWER: u32 = 32_000;
const REMEMBERS_WHEN_ASKED: &str = "anthropic/";

pub(in crate::provider) async fn models(
    http: &Client,
    endpoint: &Endpoint,
) -> Result<Vec<RemoteModel>, Failure> {
    let ask = |path| http::body(with_key(http.get(endpoint.url(path)), endpoint));
    ask("key").await?;
    let (writing, drawing) = tokio::join!(ask(THAT_USE_TOOLS), ask(THAT_DRAW));
    models::read(&writing?, &drawing.unwrap_or_default())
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
    let mut reader = Reader::keeping(Keep::Details);
    http::listen(response, LimitOf::RequestsPerDay, &mut reader, hear).await?;
    reader.answer(question.model)
}

fn request_of(question: Question<'_>) -> Request<'_> {
    let mut request = Request::new(question, MOST_PICTURES);
    let reasoning = question.thought.map(|thought| match thought {
        Thought::Usual => json!({ "enabled": true }),
        Thought::Off | Thought::At(_) => json!({ "effort": thought.effort() }),
    });
    if let Some(reasoning) = reasoning {
        request.set("reasoning", reasoning);
    }
    if let Some(longest) = question.longest_answer {
        request.set("max_tokens", longest.min(LONGEST_ANSWER).into());
    }
    request.set("session_id", mark_of(question.messages).into());
    if question.model.starts_with(REMEMBERS_WHEN_ASKED) {
        request.set("cache_control", json!({ "type": "ephemeral" }));
    }
    request.each_answer(question.messages, |answer, known| {
        let original = known.original();
        if let Some(original) = original.filter(|original| original.model == question.model) {
            answer["reasoning_details"] = original.blocks.clone().into();
        }
    });
    request.leave_out_blanks();
    request
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::provider::{ChatMessage, Original};
    use common::Effort;

    #[test]
    fn a_request_fits_the_model_behind_it() {
        let thought = json!({ "type": "reasoning.text", "text": "Hm", "index": 0 });
        let talk = [
            ChatMessage::user("Hi"),
            ChatMessage::Assistant {
                content: "Hello".into(),
                calls: Vec::new(),
                original: Some(Original {
                    model: "anthropic/claude-opus-5.6".into(),
                    follows: 0,
                    blocks: vec![thought.clone()],
                }),
            },
            ChatMessage::user("Go on"),
        ];
        let ask = |model: &'static str, thought| {
            let mut question = Question::plain(model, &talk);
            question.thought = thought;
            question.longest_answer = Some(128_000);
            serde_json::to_value(request_of(question)).unwrap()
        };
        let claude = ask("anthropic/claude-opus-5.6", Some(Thought::At(Effort::Low)));
        assert_eq!(claude["messages"][1]["reasoning_details"], json!([thought]));
        assert_eq!(claude["cache_control"]["type"], "ephemeral");
        assert_eq!(claude["reasoning"], json!({ "effort": "low" }));
        assert_eq!(claude["max_tokens"], 32_000);
        let other = ask("qwen/qwen3.8-27b", None);
        assert_eq!(other["session_id"], mark_of(&talk));
        assert!(other["messages"][1]["reasoning_details"].is_null());
        assert!(other["cache_control"].is_null() && other["reasoning"].is_null());
        let quick = ask("qwen/qwen3.8-27b", Some(Thought::Off));
        assert_eq!(quick["reasoning"], json!({ "effort": "none" }));
    }
}
