#[cfg(test)]
mod tests;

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
