use std::collections::HashMap;
use std::fmt::Write;

use crate::context::summary::clip;
use crate::provider::{Call, ChatMessage};
use crate::tools::{PROPOSE_PLAN, changed_file, steps_in};

const FIRST: &str = "[How the conversation began, word for word]";
const ANSWER: &str = "[What you answered then]";
const LATER: &str = "[What the user wrote after that, word for word]";
const PLAN: &str = "[The plan the user approved]";
const STEPS: &str = "[Your list of steps]";
const FILES: &str = "[Files you changed]";
const LEFT_OUT: &str = "[Older messages were left out here.]";

const MOST_FILES: usize = 40;
const LEAST: usize = 200;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Kept {
    first: Option<String>,
    answer: Option<String>,
    later: Vec<String>,
    plan: Option<String>,
    steps: Option<String>,
    files: Vec<String>,
}

impl Kept {
    pub fn from(old: &[ChatMessage], asked_now: Option<&ChatMessage>) -> Self {
        let mut kept = Self::default();
        let mut calls: HashMap<&str, &Call> = HashMap::new();
        for message in old {
            match message {
                ChatMessage::Summary { content } => kept = Self::read(content),
                ChatMessage::User { content, .. } if Some(message) != asked_now => {
                    kept.asked(own_words(content));
                }
                ChatMessage::Assistant {
                    content,
                    calls: made,
                    ..
                } => {
                    calls.extend(made.iter().map(|call| (&*call.id, call)));
                    if made.is_empty() {
                        kept.answered(content);
                    }
                }
                ChatMessage::Tool {
                    call,
                    failed: false,
                    ..
                } => {
                    if let Some(call) = calls.get(&**call) {
                        kept.did(call);
                    }
                }
                _ => {}
            }
        }
        kept
    }

    fn asked(&mut self, words: String) {
        if words.is_empty() {
            return;
        }
        match self.first {
            None => self.first = Some(words),
            Some(_) => self.later.push(words),
        }
    }

    fn answered(&mut self, words: &str) {
        let words = words.trim();
        let is_first = self.answer.is_none() && self.later.is_empty();
        if self.first.is_some() && is_first && !words.is_empty() {
            self.answer = Some(words.to_owned());
        }
    }

    fn did(&mut self, call: &Call) {
        if let Some(path) = changed_file(call) {
            self.files.retain(|known| *known != path);
            self.files.push(path);
        } else if let Some(steps) = steps_in(call) {
            self.steps = Some(steps);
        } else if call.name == PROPOSE_PLAN {
            let plan = serde_json::from_str::<serde_json::Value>(&call.arguments).ok();
            self.plan = plan.and_then(|input| Some(input["plan"].as_str()?.trim().to_owned()));
        }
    }

    fn read(summary: &str) -> Self {
        let mut kept = Self::default();
        let mut place = "";
        let mut block: Option<String> = None;
        for line in summary.lines().chain([""]) {
            if let Some(words) = line.strip_prefix('>') {
                let words = words.strip_prefix(' ').unwrap_or(words);
                block = Some(match block.take() {
                    Some(before) => format!("{before}\n{words}"),
                    None => words.to_owned(),
                });
                continue;
            }
            if let Some(words) = block.take() {
                kept.put(place, words);
            }
            if line.starts_with('[') {
                place = line;
            }
        }
        kept
    }

    fn put(&mut self, place: &str, words: String) {
        match place {
            FIRST => self.first = Some(words),
            ANSWER => self.answer = Some(words),
            LATER if words != LEFT_OUT => self.later.push(words),
            PLAN => self.plan = Some(words),
            STEPS => self.steps = Some(words),
            FILES => self.files = words.lines().map(str::to_owned).collect(),
            _ => {}
        }
    }

    pub fn written(&self, room: usize) -> String {
        let part = |words: &Option<String>, share: usize| {
            let words = words.as_ref()?;
            Some(clip(words, (room / share).max(LEAST)))
        };
        let mut text = String::new();
        write(&mut text, FIRST, part(&self.first, 4));
        write(&mut text, ANSWER, part(&self.answer, 10));
        write(&mut text, LATER, self.newest(room / 4));
        write(&mut text, PLAN, part(&self.plan, 4));
        write(&mut text, STEPS, part(&self.steps, 10));
        let files = self.files.iter().rev().take(MOST_FILES).rev();
        let files: Vec<&str> = files.map(String::as_str).collect();
        write(&mut text, FILES, Some(files.join("\n")));
        text.truncate(text.trim_end().len());
        text
    }

    fn newest(&self, room: usize) -> Vec<String> {
        let mut newest = Vec::new();
        let mut left = room.max(LEAST);
        for words in self.later.iter().rev() {
            let words = clip(words, (room / 2).max(LEAST));
            if words.len() > left {
                newest.push(LEFT_OUT.to_owned());
                break;
            }
            left -= words.len();
            newest.push(words);
        }
        newest.reverse();
        newest
    }
}

fn write(text: &mut String, title: &str, blocks: impl IntoIterator<Item = String>) {
    let mut blocks = blocks.into_iter().filter(|block| !block.is_empty());
    let Some(first) = blocks.next() else {
        return;
    };
    let _ = writeln!(text, "{title}");
    for block in [first].into_iter().chain(blocks) {
        for line in block.lines() {
            let _ = writeln!(text, "> {line}");
        }
        text.push('\n');
    }
}

pub(super) fn own_words(content: &str) -> String {
    let is_ours = |part: &&str| !(part.starts_with('[') && part.ends_with(']'));
    let own: Vec<&str> = content.split("\n\n").filter(is_ours).collect();
    own.join("\n\n").trim().to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::context::Budget;
    use crate::context::summary::summary;
    use serde_json::json;

    fn uses(id: &str, name: &str, input: &serde_json::Value, failed: bool) -> [ChatMessage; 2] {
        let call = Call {
            id: id.into(),
            name: name.into(),
            arguments: input.to_string(),
        };
        [
            ChatMessage::Assistant {
                content: String::new(),
                calls: vec![call],
                original: None,
            },
            ChatMessage::Tool {
                call: id.into(),
                content: "ok".into(),
                failed,
                pictures: Vec::new(),
            },
        ]
    }

    fn talk() -> Vec<ChatMessage> {
        let edits = |id, path, failed| {
            uses(
                id,
                "edit_file",
                &json!({ "path": path, "old_text": "a", "new_text": "b" }),
                failed,
            )
        };
        let steps = json!({ "tasks": [
            { "label": "Read", "state": "done" },
            { "label": "Write", "state": "active" },
        ] });
        let mut talk = vec![
            ChatMessage::user("Make a game\nin blue\n\n[Today is 2026-12-24.]"),
            ChatMessage::assistant("I will use a canvas"),
        ];
        talk.extend(uses(
            "p",
            "propose_plan",
            &json!({ "plan": "# Game\n1. Draw" }),
            false,
        ));
        talk.push(ChatMessage::user(
            "[The user wrote this meanwhile.]\n\nNo sound",
        ));
        talk.extend(uses("s", "update_tasks", &steps, false));
        talk.extend(edits("1", "a.js", false));
        talk.extend(edits("2", "b.js", true));
        talk.extend(edits("3", "c.js", false));
        talk.extend(edits("4", "a.js", false));
        talk.push(ChatMessage::user("Now?"));
        talk
    }

    #[test]
    fn what_was_said_and_done_is_kept_word_for_word() {
        let talk = talk();
        let kept = Kept::from(&talk, talk.last());
        assert_eq!(kept.first.as_deref(), Some("Make a game\nin blue"));
        assert_eq!(kept.answer.as_deref(), Some("I will use a canvas"));
        assert_eq!(kept.later, ["No sound"]);
        assert_eq!(kept.plan.as_deref(), Some("# Game\n1. Draw"));
        assert_eq!(kept.steps.as_deref(), Some("done: Read\nactive: Write"));
        assert_eq!(kept.files, ["c.js", "a.js"]);
    }

    #[test]
    fn it_is_the_same_after_many_summaries() {
        let kept = Kept::from(&talk(), None);
        let mut again = vec![summary(&kept, "## Next\n> a\n- Go on", Budget::of(16_000))];
        assert_eq!(Kept::from(&again, None), kept);
        again.push(ChatMessage::user("Red now"));
        let later = Kept::from(&again, None);
        assert_eq!(later.first, kept.first);
        assert_eq!(later.later, ["No sound", "Now?", "Red now"]);
    }

    #[test]
    fn the_beginning_and_the_end_stay_when_room_is_small() {
        let mut talk = talk();
        for i in 0..80 {
            talk.push(ChatMessage::user(format!("{i} {}", "word ".repeat(20))));
        }
        let kept = Kept::from(&talk, None);
        let written = kept.written(4000);
        assert!(written.len() < 5000, "{}", written.len());
        for part in ["Make a game", "[Older messages were", "> 79 word"] {
            assert!(written.contains(part), "{part}");
        }
        assert!(!written.contains("> 40 word"));
        assert_eq!(Kept::default().written(4000), "");
    }
}
