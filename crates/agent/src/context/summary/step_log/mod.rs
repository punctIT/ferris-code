#[cfg(test)]
mod tests;

use std::collections::HashMap;

use crate::context::summary::kept_facts::own_words;
use crate::context::summary::{clip, notes_in};
use crate::provider::{Call, ChatMessage};
use crate::tools::{
    ASK_USER, READ_FILE, aim_of, can_look_again, changed_file, in_one_line, steps_in,
};

const LONGEST_AIM: usize = 160;
const LONGEST_QUESTION: usize = 80;
const LONGEST_REPLY: usize = 400;
const LENGTHS: [Lengths; 4] = [
    Lengths::new(240, 200, usize::MAX),
    Lengths::new(160, 140, 220),
    Lengths::new(110, 90, 150),
    Lengths::new(80, 60, 100),
];

const THEY_WROTE: &str = "- The user wrote: ";
const THEY_REPLIED: &str = "- You asked the user: ";
const WROTE: &str = "- You wrote: ";
const LOOKED: &str = "- You looked at: ";
const NEWS: &str = "- News: ";
const USED: &str = "- `";
const TIMES: &str = " times)";
const MAY_GET_SHORTER: [&str; 4] = [WROTE, LOOKED, NEWS, USED];

#[derive(Clone, Copy)]
struct Lengths {
    words: usize,
    outcome: usize,
    earlier: usize,
}

impl Lengths {
    const fn new(words: usize, outcome: usize, earlier: usize) -> Self {
        Self {
            words,
            outcome,
            earlier,
        }
    }
}

struct Log<'a> {
    results: HashMap<&'a str, (&'a str, bool)>,
    lengths: Lengths,
    lines: Vec<String>,
    looks: Vec<String>,
}

pub fn step_log(old: &[ChatMessage], room: usize) -> Option<String> {
    let mut told = LENGTHS.iter().map(|lengths| Log::of(old, *lengths));
    told.find(|told| told.len() <= room)
}

impl<'a> Log<'a> {
    fn of(old: &'a [ChatMessage], lengths: Lengths) -> String {
        let results = old.iter().filter_map(|message| match message {
            ChatMessage::Tool {
                call,
                content,
                failed,
                ..
            } => Some((call.as_str(), (content.as_str(), *failed))),
            _ => None,
        });
        let mut log = Self {
            results: results.collect(),
            lengths,
            lines: Vec::new(),
            looks: Vec::new(),
        };
        for message in old {
            log.add(message);
        }
        log.end_looks();
        once_each(&log.lines).join("\n")
    }

    fn add(&mut self, message: &ChatMessage) {
        let longest = self.lengths.words;
        match message {
            ChatMessage::System { .. } | ChatMessage::Tool { .. } => {}
            ChatMessage::Summary { content } => self.go_on_from(notes_in(content)),
            ChatMessage::User { content, .. } => {
                self.say(THEY_WROTE, &own_words(content), LONGEST_QUESTION);
            }
            ChatMessage::Report { content } => self.say(NEWS, &own_words(content), longest * 2),
            ChatMessage::Assistant { content, calls, .. } => {
                let share = if calls.is_empty() { 2 } else { 1 };
                self.say(WROTE, content, longest * share);
                for call in calls {
                    self.used(call);
                }
            }
        }
    }

    fn go_on_from(&mut self, earlier: &str) {
        let most = self.lengths.earlier;
        let lines = earlier.lines().filter(|line| !line.is_empty());
        self.lines = lines.map(|line| shorter(line, most)).collect();
    }

    fn say(&mut self, who: &str, words: &str, longest: usize) {
        let words = in_short(words, longest);
        if !words.is_empty() {
            self.put(format!("{who}{words}"));
        }
    }

    fn used(&mut self, call: &Call) {
        if steps_in(call).is_some() {
            return;
        }
        let aim = aim_of(call).map(|aim| in_short(&aim, LONGEST_AIM));
        let aim = aim.unwrap_or_default();
        let name = &call.name;
        let used = format!("{USED}{}`", format!("{name} {aim}").trim_end());
        let longest = self.lengths.outcome;
        match self.results.get(call.id.as_str()).copied() {
            None => self.put(format!("{used}: no result")),
            Some((_, false)) if name == READ_FILE => self.looks.push(aim),
            Some((_, false)) if can_look_again(call) => self.looks.push(format!("{name} {aim}")),
            Some((_, false)) if changed_file(call).is_some() => self.put(format!("{used}: done")),
            Some((reply, _)) if name == ASK_USER => {
                let reply = in_short(reply, LONGEST_REPLY);
                self.put(format!("{THEY_REPLIED}{aim} {reply}"));
            }
            Some((said, _)) => self.put(format!("{used}: {}", in_short(said, longest))),
        }
    }

    fn put(&mut self, line: String) {
        self.end_looks();
        self.lines.push(line);
    }

    fn end_looks(&mut self) {
        let mut names: Vec<String> = Vec::new();
        for name in self.looks.drain(..) {
            if !names.contains(&name) {
                names.push(name);
            }
        }
        if !names.is_empty() {
            self.lines.push(format!("{LOOKED}{}", names.join(", ")));
        }
    }
}

fn once_each(lines: &[String]) -> Vec<String> {
    let counted: Vec<(&str, usize)> = lines.iter().map(|line| times(line)).collect();
    let is_ours = |line: &str| MAY_GET_SHORTER.iter().any(|start| line.starts_with(start));
    let mut kept = Vec::with_capacity(lines.len());
    for (place, (line, count)) in counted.iter().enumerate() {
        let same = |other: &&(&str, usize)| other.0 == *line;
        if !is_ours(line) {
            kept.push(lines[place].clone());
        } else if !counted[place + 1..].iter().any(|other| same(&other)) {
            let earlier: usize = counted[..place]
                .iter()
                .filter(same)
                .map(|same| same.1)
                .sum();
            kept.push(match earlier + count {
                1 => (*line).to_owned(),
                all => format!("{line} ({all}{TIMES}"),
            });
        }
    }
    kept
}

fn times(line: &str) -> (&str, usize) {
    let counted = line.strip_suffix(TIMES).and_then(|line| {
        let (line, count) = line.rsplit_once(" (")?;
        Some((line, count.parse().ok()?))
    });
    counted.unwrap_or((line, 1))
}

fn shorter(line: &str, most: usize) -> String {
    if MAY_GET_SHORTER.iter().any(|start| line.starts_with(start)) {
        let (line, count) = times(line);
        let short = clip(line, most);
        return match count {
            1 => short,
            count => format!("{short} ({count}{TIMES}"),
        };
    }
    line.to_owned()
}

fn in_short(text: &str, most: usize) -> String {
    clip(&in_one_line(text), most)
}
