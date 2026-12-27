use serde::Deserialize;
use serde_json::Value;

use crate::provider::apis::responses::reuse::{Diagnosis, why_not};
use crate::provider::failure::problem::Problem;
use crate::provider::transport::events::Events;
use crate::provider::transport::http::{self, Fresh};
use crate::provider::{Answer, Call, Failure, Original, Usage};

#[derive(Deserialize)]
#[serde(tag = "type")]
enum Event {
    #[serde(
        rename = "response.output_text.delta",
        alias = "response.refusal.delta"
    )]
    Text { delta: String },
    #[serde(rename = "response.reasoning_summary_part.added")]
    Part,
    #[serde(
        rename = "response.reasoning_summary_text.delta",
        alias = "response.reasoning_text.delta"
    )]
    Thought { delta: String },
    #[serde(rename = "response.output_item.added")]
    Begun { item: Value },
    #[serde(rename = "response.output_item.done")]
    Done { item: Value },
    #[serde(rename = "response.completed")]
    Completed { response: Ending },
    #[serde(rename = "response.incomplete")]
    Incomplete { response: Ending },
    #[serde(rename = "response.failed")]
    Failed { response: Ending },
    #[serde(rename = "error")]
    Broken(Value),
    #[serde(other)]
    Other,
}

#[derive(Deserialize)]
struct Ending {
    id: Option<String>,
    prompt_cache_diagnostics: Option<Diagnosis>,
    usage: Option<Counted>,
    error: Option<Problem>,
    incomplete_details: Option<Why>,
}

#[derive(Deserialize)]
struct Why {
    reason: Option<String>,
}

#[derive(Deserialize)]
struct Counted {
    #[serde(default)]
    input_tokens: u32,
    #[serde(default)]
    output_tokens: u32,
    input_tokens_details: Option<Details>,
}

#[derive(Deserialize)]
struct Details {
    cached_tokens: Option<u32>,
    cache_write_tokens: Option<u32>,
}

impl From<&Counted> for Usage {
    fn from(counted: &Counted) -> Self {
        let details = counted.input_tokens_details.as_ref();
        Self {
            sent: counted.input_tokens,
            reused: details.and_then(|d| d.cached_tokens).unwrap_or(0),
            answered: counted.output_tokens,
        }
    }
}

#[derive(Default)]
pub(super) struct Reader {
    events: Events,
    fresh: String,
    thought: bool,
    answer: Answer,
    items: Vec<Value>,
    id: Option<String>,
    over: bool,
}

impl http::Reader for Reader {
    fn is_over(&self) -> bool {
        self.over
    }

    fn read(&mut self, bytes: &[u8]) -> Result<Fresh, Failure> {
        let known = self.answer.content.len();
        for event in self.events.read(bytes)? {
            if event != b"[DONE]" {
                self.event(serde_json::from_slice(&event).map_err(|_| Failure::Cut)?)?;
            }
        }
        Ok(Fresh {
            thoughts: std::mem::take(&mut self.fresh),
            text: self.answer.content[known..].to_owned(),
        })
    }
}

impl Reader {
    pub(super) fn id(&self) -> Option<String> {
        self.id.clone()
    }

    pub(super) fn answer(mut self, model: &str) -> Result<Answer, Failure> {
        if !self.over {
            return Err(Failure::Cut);
        }
        if self.answer.cut_short {
            return Ok(self.answer);
        }
        self.answer.calls = self.items.iter().filter_map(call).collect();
        let mut thoughts = self.items.iter().filter(|item| is(item, "reasoning"));
        let mut thought = false;
        let whole = thoughts.all(|item| {
            thought = true;
            item["encrypted_content"].is_string()
        });
        if thought && whole {
            self.answer.original = Some(Original {
                model: model.to_owned(),
                follows: 0,
                blocks: self.items,
            });
        }
        Ok(self.answer)
    }

    fn event(&mut self, event: Event) -> Result<(), Failure> {
        match event {
            Event::Text { delta } => self.answer.content += &delta,
            Event::Part if self.thought => self.fresh += "\n\n",
            Event::Thought { delta } => {
                self.thought = true;
                self.fresh += &delta;
            }
            Event::Begun { item } => {
                if is(&item, "message") && !self.answer.content.is_empty() {
                    self.answer.content += "\n\n";
                }
            }
            Event::Done { item } => self.items.push(item),
            Event::Completed { response } => self.end(response),
            Event::Incomplete { response } => {
                let why = response.incomplete_details.as_ref();
                if why.and_then(|why| why.reason.as_deref()) == Some("content_filter") {
                    return Err(Failure::Declined);
                }
                self.answer.cut_short = true;
                self.end(response);
            }
            Event::Failed { response } => return Err(broken(response.error)),
            Event::Broken(problem) => {
                let problem = problem.get("error").unwrap_or(&problem);
                return Err(broken(Problem::deserialize(problem).ok()));
            }
            Event::Part | Event::Other => {}
        }
        Ok(())
    }

    fn end(&mut self, response: Ending) {
        self.id = response.id;
        if let Some(counted) = response.usage {
            let usage = Usage::from(&counted);
            let details = counted.input_tokens_details;
            let kept = details.and_then(|details| details.cache_write_tokens);
            self.answer.usage = Some(usage);
            self.answer.not_reused = why_not(usage, kept, response.prompt_cache_diagnostics);
        }
        self.over = true;
    }
}

fn broken(problem: Option<Problem>) -> Failure {
    let problem = problem.unwrap_or_default();
    Failure::midway(&problem.message, &problem.code)
}

fn is(item: &Value, kind: &str) -> bool {
    item["type"] == kind
}

fn call(item: &Value) -> Option<Call> {
    let text = |name: &str| item[name].as_str().map(str::to_owned);
    is(item, "function_call").then_some(())?;
    Some(Call {
        id: text("call_id")?,
        name: text("name")?,
        arguments: text("arguments").unwrap_or_default(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::provider::transport::http::Reader as _;
    use serde_json::json;

    fn read(events: &[Value]) -> Result<(String, Answer), Failure> {
        let mut reader = Reader::default();
        let mut heard = String::new();
        for event in events {
            let name = event["type"].as_str().unwrap();
            let event = format!("event: {name}\ndata: {event}\n\n");
            for bytes in event.as_bytes().chunks(9) {
                heard += &reader.read(bytes)?.text;
            }
        }
        Ok((heard, reader.answer("gpt-6.3-astra")?))
    }

    fn text(delta: &str) -> Value {
        json!({ "type": "response.output_text.delta", "output_index": 1, "delta": delta })
    }

    fn done(item: &Value) -> Value {
        json!({ "type": "response.output_item.done", "item": item })
    }

    fn end(kind: &str, more: Value) -> Value {
        let usage = json!({
            "input_tokens": 75, "input_tokens_details": { "cached_tokens": 50 },
            "output_tokens": 20,
        });
        let mut response = json!({ "status": kind, "error": null, "usage": usage });
        response
            .as_object_mut()
            .unwrap()
            .extend(more.as_object().unwrap().clone());
        json!({ "type": format!("response.{kind}"), "response": response })
    }

    fn a_call() -> Value {
        json!({
            "type": "function_call", "id": "fc_1", "call_id": "call_1",
            "name": "read_file", "arguments": "{\"path\":\"a\"}",
        })
    }

    #[test]
    fn text_calls_and_thoughts_are_read() {
        let thought =
            json!({ "type": "reasoning", "id": "rs_1", "summary": [], "encrypted_content": "x" });
        let message = json!({ "type": "message", "role": "assistant", "content": [] });
        let begun = json!({ "type": "response.output_item.added", "item": message });
        let (heard, answer) = read(&[
            json!({ "type": "response.created", "response": {} }),
            done(&thought),
            begun.clone(),
            text("Bună, "),
            text("lume"),
            done(&message),
            begun,
            text("Citesc."),
            done(&message),
            done(&a_call()),
            end("completed", json!({})),
        ])
        .unwrap();
        assert_eq!(heard, "Bună, lume\n\nCitesc.");
        assert_eq!(answer.content, heard);
        assert_eq!(answer.calls.len(), 1);
        assert_eq!(answer.calls[0].id, "call_1");
        let original = answer.original.unwrap();
        assert_eq!(
            original.blocks,
            [thought, message.clone(), message, a_call()]
        );
        let used = Usage {
            sent: 75,
            reused: 50,
            answered: 20,
        };
        assert_eq!(answer.usage, Some(used));
    }

    #[test]
    fn it_tells_what_was_paid_for_again_and_why() {
        let details = |reused: u32| {
            json!({
                "id": "resp_1",
                "usage": {
                    "input_tokens": 9000, "output_tokens": 20,
                    "input_tokens_details": { "cached_tokens": reused, "cache_write_tokens": 8000 },
                },
                "prompt_cache_diagnostics": { "type": "cache_miss", "reason": "input_changed" },
            })
        };
        let (_, answer) = read(&[text("Hi"), end("completed", details(0))]).unwrap();
        let why = answer.not_reused.unwrap();
        assert!(why.contains("9000") && why.contains("8000") && why.contains("input_changed"));
        let (_, answer) = read(&[text("Hi"), end("completed", details(7000))]).unwrap();
        assert_eq!(answer.not_reused, None);
    }

    #[test]
    fn thoughts_that_can_not_be_sent_back_are_not_kept() {
        let thought = json!({ "type": "reasoning", "id": "rs_1", "summary": [] });
        let events = [done(&thought), done(&a_call()), end("completed", json!({}))];
        let (_, answer) = read(&events).unwrap();
        assert!(answer.original.is_none() && answer.calls.len() == 1);
    }

    #[test]
    fn an_answer_can_end_too_early() {
        let why = |reason: &str| json!({ "incomplete_details": { "reason": reason } });
        let long = [
            text("Half"),
            done(&a_call()),
            end("incomplete", why("max_output_tokens")),
        ];
        let (_, answer) = read(&long).unwrap();
        assert!(answer.cut_short && answer.calls.is_empty());
        let filtered = read(&[text("Half"), end("incomplete", why("content_filter"))]);
        assert_eq!(filtered, Err(Failure::Declined));
        assert_eq!(read(&[text("Half")]), Err(Failure::Cut));
    }

    #[test]
    fn problems_in_the_middle_are_told_apart() {
        let failed = |code: &str| {
            let error = json!({ "code": code, "message": "Oops" });
            read(&[text("Half"), end("failed", json!({ "error": error }))]).unwrap_err()
        };
        assert_eq!(failed("server_error"), Failure::Busy);
        let too_large = Failure::TooLarge { most: None };
        assert_eq!(failed("context_length_exceeded"), too_large);
        let limit = Failure::LimitReached { wait: None };
        assert_eq!(failed("rate_limit_exceeded"), limit);
        assert_eq!(failed("other"), Failure::Refused("Oops".into()));
        let flat = json!({ "type": "error", "code": "server_error", "message": "Oops" });
        assert_eq!(read(&[flat]), Err(Failure::Busy));
        let nested = json!({ "type": "error", "error": { "message": "Oops" } });
        assert_eq!(read(&[nested]), Err(Failure::Refused("Oops".into())));
    }
}
