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
