use agent::provider::{Call, ChatMessage};

use super::*;

#[test]
fn no_call_is_left_without_a_result() {
    let call = |id: &str| Call {
        id: id.into(),
        name: "search".into(),
        arguments: "{}".into(),
    };
    let result = |id: &str| ChatMessage::Tool {
        call: id.into(),
        content: "found".into(),
        failed: false,
        pictures: Vec::new(),
    };
    let step = |ids: &[&str]| ChatMessage::Assistant {
        content: String::new(),
        calls: ids.iter().map(|id| call(id)).collect(),
        original: None,
    };
    let mut history = vec![step(&["a"]), result("a"), step(&["b", "c"]), result("b")];
    answer_every_call(&mut history, wording::STOPPED);
    assert_eq!(history.len(), 5);
    assert!(matches!(&history[4], ChatMessage::Tool { call, failed: true, .. } if call == "c"));
    let whole = history.clone();
    answer_every_call(&mut history, wording::STOPPED);
    assert_eq!(history, whole);
}
