mod json;
mod reading;
#[cfg(test)]
mod tests;

use crate::provider::apis::chat_completions::answer::written_calls::reading::Read;
use crate::provider::{Call, ChatMessage, ToolSpec};

const FENCE: &str = "```";
const OPENERS: [&str; 5] = [
    "<tool_call>",
    "<function_call>",
    "<tools>",
    "<|python_tag|>",
    "[TOOL_CALLS]",
];
const CLOSERS: [&str; 3] = ["</tool_call>", "</function_call>", "</tools>"];
const LONGEST_INFO: usize = 24;

#[derive(Default)]
pub(in crate::provider::apis::chat_completions) struct Written<'a> {
    tools: &'a [ToolSpec],
    given: &'a [ChatMessage],
    waiting: String,
    calls: Vec<Call>,
    inside_line: bool,
    inside_code: bool,
    fenced: bool,
    over: bool,
}

enum Look {
    Text,
    Unsure,
    Calls {
        calls: Vec<Call>,
        fenced: bool,
        length: usize,
    },
}

impl<'a> Written<'a> {
    pub fn new(tools: &'a [ToolSpec], given: &'a [ChatMessage]) -> Self {
        Self {
            tools,
            given,
            ..Self::default()
        }
    }

    pub fn text_in(&mut self, text: &str) -> String {
        if self.tools.is_empty() {
            return text.to_owned();
        }
        if self.over {
            return String::new();
        }
        self.waiting += text;
        let mut sure = String::new();
        while self.calls.is_empty() && !self.waiting.is_empty() {
            if !self.inside_line {
                match self.look() {
                    Look::Text => {}
                    Look::Unsure => return sure,
                    found @ Look::Calls { .. } => {
                        self.keep(found);
                        break;
                    }
                }
            }
            sure += &self.next_line();
        }
        while !self.calls.is_empty() && !self.over {
            self.skip_closers();
            match self.look() {
                Look::Text => {
                    self.waiting.clear();
                    self.over = true;
                }
                Look::Unsure => break,
                found @ Look::Calls { .. } => self.keep(found),
            }
        }
        sure
    }

    pub fn left_over(&mut self) -> String {
        if self.calls.is_empty() {
            std::mem::take(&mut self.waiting)
        } else {
            String::new()
        }
    }

    pub fn calls(&mut self) -> Vec<Call> {
        if self.calls.is_empty()
            && !self.inside_line
            && !self.inside_code
            && let Some((_, body)) = opened(&self.waiting)
            && let Some(broken) = reading::broken(body, self.tools)
        {
            self.waiting.clear();
            self.calls.push(broken);
        }
        std::mem::take(&mut self.calls)
    }

    fn keep(&mut self, found: Look) {
        if let Look::Calls {
            calls,
            fenced,
            length,
        } = found
        {
            self.calls.extend(calls);
            self.fenced |= fenced;
            self.waiting.drain(..length);
        }
    }

    fn next_line(&mut self) -> String {
        let end = self.waiting.find('\n').map(|at| at + 1);
        let line: String = self
            .waiting
            .drain(..end.unwrap_or(self.waiting.len()))
            .collect();
        if !self.inside_line && line.trim_start().starts_with(FENCE) {
            self.inside_code = !self.inside_code;
        }
        self.inside_line = end.is_none();
        line
    }

    fn skip_closers(&mut self) {
        loop {
            let rest = self
                .waiting
                .trim_start_matches(|c: char| c.is_whitespace() || c == ';' || c == ',');
            let closed = CLOSERS.iter().find_map(|closer| rest.strip_prefix(closer));
            let closed = closed.or_else(|| {
                let after = rest.strip_prefix(FENCE).filter(|_| self.fenced)?;
                self.fenced = false;
                Some(after)
            });
            let done = closed.is_none();
            self.waiting = closed.unwrap_or(rest).to_owned();
            if done {
                return;
            }
        }
    }

    fn look(&self) -> Look {
        let rest = self.waiting.trim_start();
        if self.inside_code {
            let maybe_the_end = !rest.starts_with(FENCE) && FENCE.starts_with(rest);
            return if maybe_the_end {
                Look::Unsure
            } else {
                Look::Text
            };
        }
        let closing = |closer: &&str| closer.starts_with(rest);
        if !self.calls.is_empty() && CLOSERS.iter().any(closing) {
            return Look::Unsure;
        }
        let Some((fenced, body)) = opened(rest) else {
            return Look::Unsure;
        };
        match reading::read(body, self.tools) {
            Read::Text => Look::Text,
            Read::Unsure => Look::Unsure,
            Read::Calls { written, .. } if self.was_given(written) => Look::Text,
            Read::Calls { calls, written } => {
                let before = self.waiting.len() - body.len();
                Look::Calls {
                    calls,
                    fenced,
                    length: before + written.len(),
                }
            }
        }
    }

    fn was_given(&self, written: &str) -> bool {
        let given = |message: &&ChatMessage| !matches!(message, ChatMessage::Assistant { .. });
        self.given.iter().filter(given).any(|message| {
            let mut lines = written.lines().map(str::trim);
            lines.all(|line| message.content().contains(line))
        })
    }
}

fn opened(text: &str) -> Option<(bool, &str)> {
    let mut rest = text.trim_start();
    let mut fenced = false;
    if let Some(after) = rest.strip_prefix(FENCE) {
        fenced = true;
        rest = match after.split_once('\n') {
            Some((_, body)) => body.trim_start(),
            None if after.len() <= LONGEST_INFO => return None,
            None => after,
        };
    } else if FENCE.starts_with(rest) {
        return None;
    }
    let opener = OPENERS
        .iter()
        .find(|opener| opener.starts_with(rest) || rest.starts_with(**opener));
    if let Some(opener) = opener {
        rest = rest.strip_prefix(opener)?.trim_start();
    }
    (!rest.is_empty()).then_some((fenced, rest))
}
