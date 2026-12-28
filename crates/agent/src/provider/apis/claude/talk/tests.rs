use super::*;

const MODEL: &str = "claude-opus-5-6";

fn question<'a>(messages: &'a [ChatMessage], model: &'a str) -> Question<'a> {
    Question::plain(model, messages)
}

fn call(id: &str) -> Call {
    Call {
        id: id.into(),
        name: "read_file".into(),
        arguments: r#"{"path":"a.rs"}"#.into(),
    }
}

fn result(id: &str, content: &str) -> ChatMessage {
    ChatMessage::Tool {
        call: id.into(),
        content: content.into(),
        failed: false,
        pictures: Vec::new(),
    }
}

fn thought(before: &[ChatMessage], id: &str) -> ChatMessage {
    let follows = Talk::new(&question(before, MODEL)).follows;
    let call = call(id);
    let blocks = [
        vec![json!({ "type": "thinking", "thinking": "", "signature": id })],
        plain("", std::slice::from_ref(&call)),
    ];
    ChatMessage::Assistant {
        content: String::new(),
        calls: vec![call],
        original: Some(Original {
            model: MODEL.into(),
            follows,
            blocks: blocks.concat(),
        }),
    }
}

fn thoughts(messages: &[ChatMessage], model: &str) -> Vec<bool> {
    let talk = Talk::new(&question(messages, model));
    let list = talk.messages.as_array().unwrap().iter();
    let answers = list.filter(|m| m["role"] == "assistant");
    answers
        .map(|m| m["content"][0]["type"] == "thinking")
        .collect()
}

fn working() -> Vec<ChatMessage> {
    let mut talk = vec![ChatMessage::system("Be brief."), ChatMessage::user("Look")];
    for id in ["a", "b"] {
        talk.push(thought(&talk, id));
        talk.push(result(id, "fn main() {}"));
    }
    talk
}

#[test]
fn thoughts_go_back_only_while_nothing_before_them_changed() {
    let talk = working();
    assert_eq!(thoughts(&talk, MODEL), [true, true]);
    assert_eq!(thoughts(&talk, "claude-haiku-5-5"), [false, false]);

    let mut shorter = talk.clone();
    shorter[3] = result("a", "removed");
    assert_eq!(thoughts(&shorter, MODEL), [false, false]);
    shorter.push(thought(&shorter, "c"));
    assert_eq!(thoughts(&shorter, MODEL), [false, false, true]);

    let mut other = talk;
    other[0] = ChatMessage::system("Be long.");
    assert_eq!(thoughts(&other, MODEL), [false, false]);
}

#[test]
fn results_of_one_step_travel_together() {
    let talk = [
        ChatMessage::user("Look"),
        ChatMessage::Assistant {
            content: "I'll read both. ".into(),
            calls: vec![call("a"), call("b")],
            original: None,
        },
        result("a", "1"),
        result("b", "2"),
        ChatMessage::user("Go on"),
    ];
    let talk = Talk::new(&question(&talk, MODEL));
    let list = talk.messages.as_array().unwrap();
    assert_eq!(list.len(), 4);
    assert_eq!(list[1]["content"][0]["text"], "I'll read both.");
    assert_eq!(list[1]["content"][2]["input"]["path"], "a.rs");
    assert_eq!(list[2]["content"].as_array().unwrap().len(), 2);
    assert_eq!(list[2]["content"][1]["tool_use_id"], "b");
    assert_eq!(talk.messages().unwrap().len(), 4);
}

#[test]
fn blank_messages_are_left_out() {
    let talk = [
        ChatMessage::user("Hi"),
        ChatMessage::assistant("  "),
        ChatMessage::user("Hello?"),
    ];
    let talk = Talk::new(&question(&talk, MODEL));
    assert_eq!(talk.messages.as_array().unwrap().len(), 2);
    assert!(talk.system.is_empty());
}
