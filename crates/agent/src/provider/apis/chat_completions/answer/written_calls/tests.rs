use serde_json::{Value, json};

use crate::provider::apis::chat_completions::answer::written_calls::*;

const WRITE: &str = "{\n  \"name\": \"write_file\",\n  \"arguments\": {\n    \"path\": \"src/main.rs\",\n    \"content\": \"fn main() {\\n    println!(\\\"Merry Christmas\\\");\\n}\\n\"\n  }\n}";

fn tools() -> Vec<ToolSpec> {
    let tool = |name: &str| ToolSpec {
        name: name.to_owned().into(),
        description: "".into(),
        parameters: Value::Null,
    };
    ["write_file", "read_file"].map(tool).to_vec()
}

fn heard(answer: &str, given: &[ChatMessage]) -> (String, Vec<Call>) {
    let tools = tools();
    let mut first = None;
    for size in [1, 2, 5, 17, 10_000] {
        let mut written = Written::new(&tools, given);
        let letters: Vec<char> = answer.chars().collect();
        let pieces = letters.chunks(size).map(String::from_iter);
        let mut text: String = pieces.map(|piece| written.text_in(&piece)).collect();
        let calls = written.calls();
        text += &written.left_over();
        let now = (text, calls);
        assert_eq!(*first.get_or_insert_with(|| now.clone()), now, "{size}");
    }
    first.unwrap()
}

fn names(calls: &[Call]) -> Vec<&str> {
    calls.iter().map(|call| call.name.as_str()).collect()
}

#[test]
fn a_call_written_as_text_is_a_call() {
    let small = r#"{"name":"read_file","parameters":{"path":"a"}}"#;
    let wrapped = r#"{"type":"function","function":{"name":"read_file","arguments":"{}"}}"#;
    for answer in [
        WRITE.to_owned(),
        format!("```json\n{WRITE}\n```"),
        format!("```\n{WRITE}\n```\n"),
        format!("<tool_call>\n{WRITE}\n</tool_call>"),
        format!("```xml\n<tools>\n{WRITE}\n</tools>\n```\nThe file is there now."),
        format!("[TOOL_CALLS][{WRITE}]"),
        format!("<|python_tag|>{WRITE}"),
    ] {
        let (text, calls) = heard(&answer, &[]);
        assert_eq!(text, "", "{answer}");
        assert_eq!(names(&calls), ["write_file"], "{answer}");
        let input = calls[0].input().unwrap();
        assert_eq!(input["path"], "src/main.rs");
        let content = input["content"].as_str().unwrap();
        assert!(content.contains("println!(\"Merry Christmas\");\n"));
    }
    for answer in [small, wrapped] {
        assert_eq!(names(&heard(answer, &[]).1), ["read_file"]);
    }
}

#[test]
fn what_is_said_before_a_call_stays_and_what_follows_does_not() {
    let read = r#"{"name": "read_file", "arguments": {"path": "a"}}"#;
    let answer = format!("I'll look first.\n\n```json\n{read}\n```\n```json\n{WRITE}\n```\nDone!");
    let (text, calls) = heard(&answer, &[]);
    assert_eq!(text, "I'll look first.\n");
    assert_eq!(names(&calls), ["read_file", "write_file"]);
    let two = format!("<tool_call>\n{read}\n</tool_call>\n<tool_call>\n{WRITE}\n</tool_call>");
    assert_eq!(heard(&two, &[]).1.len(), 2);
}

#[test]
fn everything_else_stays_as_it_was_written() {
    for answer in [
        "",
        " \n",
        "Hello [there](a) {x}\n- [ ] one\n[x]: b\n<b>bold</b>\n{\n  ok\n}",
        "```json\n{\"name\": \"my-app\", \"version\": \"1.0.0\"}\n```\nThat's `package.json`.",
        "```json\n{\"name\": \"get_weather\", \"arguments\": {\"city\": \"Iași\"}}\n```",
        "```json\n{\"name\": \"read_file\", \"kind\": \"tool\"}\n```\nDone",
        "```rust\nfn main() {}\n```\n\n```json\n{\"type\": \"module\"}\n```",
        "```md\nFor example:\n{\"name\": \"read_file\", \"arguments\": {}}\n```\nEnd",
        "Use {\"name\": \"read_file\", \"arguments\": {}} for that.",
        "[1, 2]\n``",
        "<",
    ] {
        assert_eq!(heard(answer, &[]), (answer.to_owned(), vec![]));
    }
}

#[test]
fn a_call_that_was_only_quoted_is_not_made() {
    let numbered: String = (WRITE.lines().enumerate())
        .map(|(i, line)| format!("{}\t{line}\n", i + 1))
        .collect();
    let read = ChatMessage::Tool {
        call: "1".into(),
        content: numbered,
        failed: false,
        pictures: Vec::new(),
    };
    let answer = format!("The file has:\n```json\n{WRITE}\n```\n");
    let given = [ChatMessage::user("What is in call.json?"), read];
    assert_eq!(heard(&answer, &given), (answer.clone(), vec![]));
    let own = [ChatMessage::assistant(WRITE)];
    assert_eq!(heard(&answer, &own).1.len(), 1);
}

#[test]
fn a_broken_call_still_reaches_the_tool_so_the_model_can_repeat_it() {
    let raw =
        "{\"name\": \"write_file\", \"arguments\": {\"path\": \"a\", \"content\": \"one\ntwo\"}}";
    let calls = heard(&format!("```json\n{raw}\n```"), &[]).1;
    assert_eq!(
        calls[0].input().unwrap(),
        json!({"path": "a", "content": "one\ntwo"})
    );

    let quotes = r#"{"name": "write_file", "arguments": {"path": "a", "content": "say("hi")"}}"#;
    let unfinished = r#"{"name": "write_file", "arguments": {"path": "a", "content": "say"#;
    for broken in [quotes, unfinished] {
        let (text, calls) = heard(&format!("```json\n{broken}\n```"), &[]);
        assert_eq!((text.as_str(), names(&calls)), ("", vec!["write_file"]));
        assert_eq!(calls[0].input(), None);
    }
}

#[test]
fn without_tools_nothing_waits() {
    let mut written = Written::default();
    assert_eq!(written.text_in("```json\n{\"name\""), "```json\n{\"name\"");
    assert!(written.calls().is_empty() && written.left_over().is_empty());
}
