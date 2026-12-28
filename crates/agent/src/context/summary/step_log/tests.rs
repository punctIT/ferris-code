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
    let run =
        |command: &str, said, failed| ("run_command", json!({ "command": command }), said, failed);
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
