use serde_json::json;

use super::*;
use crate::context::Budget;
use crate::context::summary::summary;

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
