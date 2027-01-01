use serde_json::json;

use super::*;
use crate::provider::transport::http::Reader as _;

fn read(events: &[Value]) -> Result<(String, Answer), Failure> {
    let mut reader = Reader::default();
    let mut heard = String::new();
    for event in events {
        let name = event["type"].as_str().unwrap();
        let event = format!("event: {name}\ndata: {event}\n\n");
        for bytes in event.as_bytes().chunks(9) {
            heard += &reader.read(bytes)?.text;
        }
    }
    Ok((heard, reader.answer("gpt-6.3-astra")?))
}

fn text(delta: &str) -> Value {
    json!({ "type": "response.output_text.delta", "output_index": 1, "delta": delta })
}

fn done(item: &Value) -> Value {
    json!({ "type": "response.output_item.done", "item": item })
}

fn end(kind: &str, more: Value) -> Value {
    let usage = json!({
        "input_tokens": 75, "input_tokens_details": { "cached_tokens": 50 },
        "output_tokens": 20,
    });
    let mut response = json!({ "status": kind, "error": null, "usage": usage });
    response
        .as_object_mut()
        .unwrap()
        .extend(more.as_object().unwrap().clone());
    json!({ "type": format!("response.{kind}"), "response": response })
}

fn a_call() -> Value {
    json!({
        "type": "function_call", "id": "fc_1", "call_id": "call_1",
        "name": "read_file", "arguments": "{\"path\":\"a\"}",
    })
}

#[test]
fn text_calls_and_thoughts_are_read() {
    let thought =
        json!({ "type": "reasoning", "id": "rs_1", "summary": [], "encrypted_content": "x" });
    let message = json!({ "type": "message", "role": "assistant", "content": [] });
    let begun = json!({ "type": "response.output_item.added", "item": message });
    let (heard, answer) = read(&[
        json!({ "type": "response.created", "response": {} }),
        done(&thought),
        begun.clone(),
        text("Bună, "),
        text("lume"),
        done(&message),
        begun,
        text("Citesc."),
        done(&message),
        done(&a_call()),
        end("completed", json!({})),
    ])
    .unwrap();
    assert_eq!(heard, "Bună, lume\n\nCitesc.");
    assert_eq!(answer.content, heard);
    assert_eq!(answer.calls.len(), 1);
    assert_eq!(answer.calls[0].id, "call_1");
    let original = answer.original.unwrap();
    assert_eq!(
        original.blocks,
        [thought, message.clone(), message, a_call()]
    );
    let used = Usage {
        sent: 75,
        reused: 50,
        answered: 20,
    };
    assert_eq!(answer.usage, Some(used));
}

#[test]
fn it_tells_what_was_paid_for_again_and_why() {
    let details = |reused: u32| {
        json!({
            "id": "resp_1",
            "usage": {
                "input_tokens": 9000, "output_tokens": 20,
                "input_tokens_details": { "cached_tokens": reused, "cache_write_tokens": 8000 },
            },
            "prompt_cache_diagnostics": { "type": "cache_miss", "reason": "input_changed" },
        })
    };
    let (_, answer) = read(&[text("Hi"), end("completed", details(0))]).unwrap();
    let why = answer.not_reused.unwrap();
    assert!(why.contains("9000") && why.contains("8000") && why.contains("input_changed"));
    let (_, answer) = read(&[text("Hi"), end("completed", details(7000))]).unwrap();
    assert_eq!(answer.not_reused, None);
}

#[test]
fn thoughts_that_can_not_be_sent_back_are_not_kept() {
    let thought = json!({ "type": "reasoning", "id": "rs_1", "summary": [] });
    let events = [done(&thought), done(&a_call()), end("completed", json!({}))];
    let (_, answer) = read(&events).unwrap();
    assert!(answer.original.is_none() && answer.calls.len() == 1);
}

#[test]
fn an_answer_can_end_too_early() {
    let why = |reason: &str| json!({ "incomplete_details": { "reason": reason } });
    let long = [
        text("Half"),
        done(&a_call()),
        end("incomplete", why("max_output_tokens")),
    ];
    let (_, answer) = read(&long).unwrap();
    assert!(answer.cut_short && answer.calls.is_empty());
    let filtered = read(&[text("Half"), end("incomplete", why("content_filter"))]);
    assert_eq!(filtered, Err(Failure::Declined));
    assert_eq!(read(&[text("Half")]), Err(Failure::Cut));
}

#[test]
fn problems_in_the_middle_are_told_apart() {
    let failed = |code: &str| {
        let error = json!({ "code": code, "message": "Oops" });
        read(&[text("Half"), end("failed", json!({ "error": error }))]).unwrap_err()
    };
    assert_eq!(failed("server_error"), Failure::Busy);
    let too_large = Failure::TooLarge { most: None };
    assert_eq!(failed("context_length_exceeded"), too_large);
    let limit = Failure::LimitReached { wait: None };
    assert_eq!(failed("rate_limit_exceeded"), limit);
    assert_eq!(failed("other"), Failure::Refused("Oops".into()));
    let flat = json!({ "type": "error", "code": "server_error", "message": "Oops" });
    assert_eq!(read(&[flat]), Err(Failure::Busy));
    let nested = json!({ "type": "error", "error": { "message": "Oops" } });
    assert_eq!(read(&[nested]), Err(Failure::Refused("Oops".into())));
}
