#[cfg(test)]
mod tests;

use std::time::{SystemTime, UNIX_EPOCH};

use serde_json::Value;

use crate::provider::apis::chat_completions::answer::thoughts::Filter;
use crate::provider::apis::chat_completions::answer::written_calls::Written;
use crate::provider::apis::chat_completions::wire::{CallDelta, Chunk, Said};
use crate::provider::transport::events::Events;
use crate::provider::transport::http::{self, Fresh};
use crate::provider::{Answer, Call, Failure, Original};

#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub(in crate::provider) enum Keep {
    #[default]
    Extras,
    Words,
    Details,
}

#[derive(Default)]
pub(in crate::provider) struct Reader<'a> {
    keep: Keep,
    words: String,
    details: Vec<Value>,
    fresh: String,
    events: Events,
    answer: Answer,
    thoughts: Filter,
    written: Written<'a>,
    places: Vec<usize>,
    extras: Vec<Value>,
    finished: bool,
    over: bool,
}

impl http::Reader for Reader<'_> {
    fn is_over(&self) -> bool {
        self.over
    }

    fn read(&mut self, bytes: &[u8]) -> Result<Fresh, Failure> {
        let known = self.answer.content.len();
        for event in self.events.read(bytes)? {
            self.event(&event)?;
        }
        Ok(Fresh {
            thoughts: std::mem::take(&mut self.fresh),
            text: self.answer.content[known..].to_owned(),
        })
    }
}

impl<'a> Reader<'a> {
    pub(in crate::provider) fn keeping(keep: Keep) -> Self {
        Self {
            keep,
            ..Self::default()
        }
    }

    pub(in crate::provider::apis::chat_completions) fn minding(written: Written<'a>) -> Self {
        Self {
            written,
            ..Self::default()
        }
    }

    pub(in crate::provider::apis::chat_completions) fn heard(&self) -> usize {
        self.answer.content.len()
    }

    pub(in crate::provider) fn answer(mut self, model: &str) -> Result<Answer, Failure> {
        if !self.finished {
            return Err(Failure::Cut);
        }
        let last = self.thoughts.left_over();
        self.answer.content += &self.written.text_in(&last);
        if self.answer.calls.is_empty() && !self.answer.cut_short {
            self.answer.calls = self.written.calls();
        }
        self.answer.content += &self.written.left_over();
        if self.answer.cut_short {
            self.answer.calls.clear();
        } else {
            let blocks = match self.keep {
                Keep::Extras => self.extras,
                Keep::Words => Vec::new(),
                Keep::Details => self.details,
            };
            self.answer.original = if !self.words.is_empty() {
                Some(Original::of_words(model, self.words))
            } else if blocks.iter().any(|block| !block.is_null()) {
                Some(Original {
                    model: model.to_owned(),
                    follows: 0,
                    blocks,
                })
            } else {
                None
            };
        }
        let now = SystemTime::now().duration_since(UNIX_EPOCH);
        let now = now.map_or(0, |time| time.as_nanos());
        for (i, call) in self.answer.calls.iter_mut().enumerate() {
            if call.id.is_empty() {
                call.id = format!("call_{now:x}_{i}");
            }
        }
        Ok(self.answer)
    }

    fn event(&mut self, data: &[u8]) -> Result<(), Failure> {
        if data == b"[DONE]" {
            self.over = true;
            return Ok(());
        }
        let chunk: Chunk = serde_json::from_slice(data).map_err(|_| Failure::Cut)?;
        if let Some(problem) = chunk.error {
            return Err(Failure::midway(&problem.message, &problem.code));
        }
        if let Some(usage) = chunk.usage.or(chunk.x_groq.and_then(|extra| extra.usage)) {
            self.answer.usage = Some(usage.into());
        }
        if let Some(choice) = chunk.choices.into_iter().next() {
            self.fresh += &choice.delta.thoughts();
            match self.keep {
                Keep::Extras => {}
                Keep::Words => {
                    let said = choice.delta.content.as_ref();
                    self.words += &said.map(Said::thoughts).unwrap_or_default();
                    self.words += &choice.delta.reasoning_content.unwrap_or_default();
                }
                Keep::Details => {
                    let details = choice.delta.reasoning_details.into_iter().flatten();
                    details.for_each(|detail| self.detail(detail));
                }
            }
            let content = choice.delta.content.map(Said::answer).unwrap_or_default();
            let content = self.thoughts.answer_in(&content);
            self.fresh += &self.thoughts.heard();
            self.answer.content += &self.written.text_in(&content);
            for delta in choice.delta.tool_calls.into_iter().flatten() {
                self.call(delta);
            }
            if let Some(reason) = choice.finish_reason {
                match reason.as_str() {
                    "content_filter" => return Err(Failure::Declined),
                    "error" => return Err(Failure::Cut),
                    _ => {}
                }
                self.finished = true;
                self.answer.cut_short = matches!(reason.as_str(), "length" | "model_length");
            }
        }
        Ok(())
    }

    fn detail(&mut self, detail: Value) {
        let last = self.details.last_mut();
        let goes_on = matches!(
            detail["type"].as_str(),
            Some("reasoning.text" | "reasoning.summary")
        );
        let same = |last: &&mut Value| {
            let same = |name: &str| last[name] == detail[name];
            goes_on && same("type") && same("index")
        };
        let Some(last) = last.filter(same) else {
            self.details.push(detail);
            return;
        };
        let Value::Object(detail) = detail else {
            return;
        };
        for (name, value) in detail {
            match (last[&name].as_str(), value.as_str()) {
                (Some(known), Some(more)) if matches!(name.as_str(), "text" | "summary") => {
                    last[&name] = format!("{known}{more}").into();
                }
                _ if value.is_null() => {}
                _ => last[&name] = value,
            }
        }
    }

    fn call(&mut self, delta: CallDelta) {
        let id = delta.id.unwrap_or_default();
        let function = delta.function.unwrap_or_default();
        let name = function.name.unwrap_or_default();
        let known = self.places.iter().rposition(|place| *place == delta.index);
        let known = known.filter(|at| {
            let call = &self.answer.calls[*at];
            if id.is_empty() {
                name.is_empty() || call.name.is_empty()
            } else {
                call.id == id
            }
        });
        let at = known.unwrap_or_else(|| {
            self.places.push(delta.index);
            self.extras.push(Value::Null);
            self.answer.calls.push(Call {
                id,
                name: String::new(),
                arguments: String::new(),
            });
            self.places.len() - 1
        });
        let call = &mut self.answer.calls[at];
        call.name += &name;
        call.arguments += function.arguments.as_deref().unwrap_or_default();
        if let Some(extra) = delta.extra_content {
            self.extras[at] = extra;
        }
    }
}
