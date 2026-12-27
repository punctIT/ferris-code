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

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};

    use super::*;
    use crate::context::Budget;
    use crate::context::summary::{Kept, summary};

    fn step(words: &str, uses: &[(&str, Value, &str, bool)]) -> Vec<ChatMessage> {
        let id = |place: usize| format!("{words}{place}{}", uses[place].1);
        let calls = uses
            .iter()
            .enumerate()
            .map(|(place, (name, input, ..))| Call {
                id: id(place),
                name: (*name).into(),
                arguments: input.to_string(),
            });
        let mut said = vec![ChatMessage::Assistant {
            content: words.into(),
            calls: calls.collect(),
            original: None,
        }];
        let results = uses.iter().enumerate();
        said.extend(
            results.map(|(place, (_, _, content, failed))| ChatMessage::Tool {
                call: id(place),
                content: (*content).into(),
                failed: *failed,
                pictures: Vec::new(),
            }),
        );
        said
    }

    fn talk() -> Vec<ChatMessage> {
        let read = |path: &str| ("read_file", json!({ "path": path }), "1\ta", false);
        let run = |command: &str, said, failed| {
            ("run_command", json!({ "command": command }), said, failed)
        };
        let mut talk = vec![ChatMessage::user("Start it\n\n[Today is 2026-12-27.]")];
        talk.extend(step("", &[read("a.js"), read("b.js")]));
        let search = json!({ "pattern": "port", "path": "src" });
        let search = ("search", search, "a.js\n1: port", false);
        talk.extend(step("", &[read("a.js"), search]));
        let tasks = json!({ "tasks": [{ "label": "Run", "state": "active" }] });
        talk.extend(step(
            "It needs a port.",
            &[
                ("update_tasks", tasks, "Shown", false),
                run("npm\n start", "Exit code 1\nport 3000 is taken", true),
            ],
        ));
        let change = json!({ "path": "a.js", "old_text": "3000", "new_text": "3001" });
        talk.extend(step("", &[("edit_file", change, "Changed a.js", false)]));
        let color = json!({ "question": "Which color?" });
        talk.extend(step("", &[("ask_user", color, "They said: blue", false)]));
        talk.push(ChatMessage::report("[The app looked back at your work.]"));
        talk.push(ChatMessage::report("Agent 1: all tests pass"));
        talk.push(ChatMessage::assistant("It runs on 3001."));
        talk
    }

    #[test]
    fn every_step_leaves_one_short_line() {
        let expected = "\
- The user wrote: Start it
- You looked at: a.js, b.js, search port
- You wrote: It needs a port.
- `run_command npm start`: Exit code 1 port 3000 is taken
- `edit_file a.js`: done
- You asked the user: Which color? They said: blue
- News: Agent 1: all tests pass
- You wrote: It runs on 3001.";
        assert_eq!(step_log(&talk(), 4000).as_deref(), Some(expected));
    }

    #[test]
    fn a_later_log_goes_on_from_the_earlier_one() {
        let earlier = step_log(&talk(), 4000).unwrap();
        let mut later = vec![summary(&Kept::default(), &earlier, Budget::of(16_000))];
        later.push(ChatMessage::user("Stop it"));
        let both = format!("{earlier}\n- The user wrote: Stop it");
        assert_eq!(step_log(&later, 4000), Some(both));
    }

    #[test]
    fn what_happened_again_is_told_once() {
        let look = || step("", &[("read_file", json!({ "path": "a.js" }), "…", false)]);
        let mut talk = [look(), step("Again.", &[]), look()].concat();
        let log = step_log(&talk, 4000).unwrap();
        assert_eq!(log, "- You wrote: Again.\n- You looked at: a.js (2 times)");
        talk = vec![summary(&Kept::default(), &log, Budget::of(16_000))];
        talk.extend([look(), step("Again.", &[])].concat());
        let log = step_log(&talk, 4000).unwrap();
        let expected = "- You looked at: a.js (3 times)\n- You wrote: Again. (2 times)";
        assert_eq!(log, expected);
    }

    #[test]
    fn too_much_for_a_log_is_left_to_the_model() {
        let long = "it said a lot ".repeat(60);
        let make = |place: usize| {
            let command = json!({ "command": format!("make {place}") });
            step("", &[("run_command", command, long.as_str(), false)])
        };
        let talk: Vec<ChatMessage> = (0..10).flat_map(make).collect();
        let (roomy, small) = (step_log(&talk, 9000), step_log(&talk, 1500));
        let (roomy, small) = (roomy.unwrap(), small.unwrap());
        assert!(roomy.len() > 2000 && small.len() < 1500 && small.lines().count() == 10);
        assert_eq!(step_log(&talk, 600), None);
    }

    #[test]
    fn older_steps_get_shorter_but_never_the_notes_of_a_model() {
        let notes = format!("## Known\n- {}", "a fact ".repeat(40).trim());
        let steps = "- `run_command make`: it said a lot ".repeat(12);
        let reply = format!("- You asked the user: Which? {}", "blue ".repeat(30).trim());
        let before = format!("{notes}\n{reply}\n{steps}");
        let old = [summary(&Kept::default(), &before, Budget::of(16_000))];
        let short = step_log(&old, 660).unwrap();
        assert!(short.starts_with(&format!("{notes}\n{reply}\n- `run")));
        assert!(short.ends_with("it said a lot"));
    }
}
