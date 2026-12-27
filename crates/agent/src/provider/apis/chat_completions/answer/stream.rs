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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::provider::transport::http::Reader as _;

    const ANSWER: &str = concat!(
        ": keep-alive\r\n\r\n",
        "data: {\"choices\":[{\"index\":0,\"delta\":{\"role\":\"assistant\",\"content\":\"\"},\"finish_reason\":null}]}\r\n\r\n",
        "data: {\"choices\":[{\"index\":0,\"delta\":{\"reasoning\":\"hm\"}}]}\n\n",
        "data: {\"choices\":[{\"index\":0,\"delta\":{\"content\":\"Bună, \"}}]}\n\n",
        "data:{\"choices\":[{\"index\":0,\"delta\":{\"content\":\"lume\"}}]}\n\n",
        "data: {\"choices\":[{\"index\":0,\"delta\":{},\"finish_reason\":\"stop\"}],\"x_groq\":{\"id\":\"r\",\"usage\":{\"prompt_tokens\":7,\"completion_tokens\":3,\"total_time\":0.1}}}\n\n",
        "data: [DONE]\n\n",
    );

    fn delta(text: &str) -> String {
        format!("data: {{\"choices\":[{{\"index\":0,\"delta\":{text}}}]}}\n\n")
    }

    const CALLED: &str =
        "data: {\"choices\":[{\"index\":0,\"delta\":{},\"finish_reason\":\"tool_calls\"}]}\n\n";

    #[test]
    fn an_answer_reads_the_same_however_it_is_split() {
        for size in [1, 2, 3, 7, 64, 100_000] {
            let mut reader = Reader::default();
            let mut heard = String::new();
            let mut thoughts = String::new();
            for bytes in ANSWER.as_bytes().chunks(size) {
                let fresh = reader.read(bytes).unwrap();
                heard += &fresh.text;
                thoughts += &fresh.thoughts;
            }
            assert!(reader.is_over());
            let answer = reader.answer("m").unwrap();
            assert_eq!((heard.as_str(), thoughts.as_str()), ("Bună, lume", "hm"));
            assert_eq!(answer.content, heard);
            assert!(!answer.cut_short && answer.calls.is_empty());
            let usage = answer.usage.unwrap();
            assert_eq!(usage.sent + usage.answered, 10);
        }
    }

    #[test]
    fn calls_are_put_together_from_their_pieces() {
        let pieces = [
            r#"{"tool_calls":[{"index":0,"id":"a","type":"function","function":{"name":"search","arguments":""}}]}"#,
            r#"{"tool_calls":[{"index":0,"function":{"arguments":"{\"pattern\":"}}]}"#,
            r#"{"tool_calls":[{"index":0,"function":{"arguments":"\"x\"}"}},{"index":1,"id":"b","function":{"name":"read_file","arguments":"{}"}}]}"#,
        ];
        let mut reader = Reader::default();
        for piece in pieces {
            reader.read(delta(piece).as_bytes()).unwrap();
        }
        reader.read(CALLED.as_bytes()).unwrap();
        let calls = reader.answer("m").unwrap().calls;
        let calls: Vec<(&str, &str, &str)> = calls
            .iter()
            .map(|c| (c.id.as_str(), c.name.as_str(), c.arguments.as_str()))
            .collect();
        let expected = [
            ("a", "search", r#"{"pattern":"x"}"#),
            ("b", "read_file", "{}"),
        ];
        assert_eq!(calls, expected);
    }

    #[test]
    fn calls_that_share_a_place_are_told_apart_by_their_names() {
        let mut reader = Reader::default();
        for id in ["a", "b"] {
            let call = format!(
                r#"{{"tool_calls":[{{"index":0,"id":"{id}","function":{{"name":"{id}","arguments":"{{}}"}}}}]}}"#
            );
            reader.read(delta(&call).as_bytes()).unwrap();
        }
        reader.read(CALLED.as_bytes()).unwrap();
        assert_eq!(reader.answer("m").unwrap().calls.len(), 2);
    }

    #[test]
    fn calls_without_a_name_tag_or_a_place_stay_apart_and_keep_what_came_with_them() {
        let call = |name: &str, extra: &str| {
            let function = format!(r#""function":{{"name":"{name}","arguments":"{{}}"}}"#);
            delta(&format!(
                r#"{{"tool_calls":[{{"id":"",{function}{extra}}}]}}"#
            ))
        };
        let mut reader = Reader::default();
        let signed = r#","extra_content":{"google":{"thought_signature":"s"}}"#;
        reader.read(call("a", signed).as_bytes()).unwrap();
        reader.read(call("b", "").as_bytes()).unwrap();
        reader.read(CALLED.as_bytes()).unwrap();
        let answer = reader.answer("m").unwrap();
        let names: Vec<_> = answer.calls.iter().map(|call| call.name.as_str()).collect();
        assert_eq!(names, ["a", "b"]);
        let original = answer.original.unwrap();
        assert_eq!(original.blocks[0]["google"]["thought_signature"], "s");
        assert!(original.blocks[1].is_null());
        assert_ne!(answer.calls[0].id, answer.calls[1].id);
    }

    #[test]
    fn an_answer_without_an_end_is_not_an_answer() {
        let mut reader = Reader::default();
        reader
            .read(delta(r#"{"content":"Half"}"#).as_bytes())
            .unwrap();
        assert_eq!(reader.answer("m"), Err(Failure::Cut));
    }

    #[test]
    fn an_error_in_the_middle_is_noticed() {
        let mut reader = Reader::default();
        let line = b"data: {\"error\":{\"message\":\"Out of memory\"}}\n";
        let failure = reader.read(line).unwrap_err();
        assert_eq!(failure, Failure::Refused("Out of memory".into()));
        let nonsense = Reader::default().read(b"data: {oops\n");
        assert_eq!(nonsense, Err(Failure::Cut));
        let call = b"data: {\"error\":{\"message\":\"x\",\"code\":\"tool_use_failed\"}}\n";
        let failure = Reader::default().read(call).unwrap_err();
        assert_eq!(failure, Failure::BadCall);
    }
}
