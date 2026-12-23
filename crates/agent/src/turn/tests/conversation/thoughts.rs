use common::Effort;

use crate::provider::Thought;
use crate::turn::tests::*;

fn heard(api: Api, reply: Reply) -> (String, String) {
    let model = FakeModel::start(vec![reply]);
    let mut task = task(api, &model, vec![ChatMessage::user("Why?")]);
    task.model.thought = Some(Thought::Usual);
    let person = Person::default();
    let outcome = play(&task, &person).unwrap();
    assert_eq!(outcome.said, person.heard());
    (person.thoughts(), person.heard())
}

#[test]
fn thoughts_are_heard_apart_from_the_answer() {
    let shapes = [
        json!({ "reasoning": "Hm, so" }),
        json!({ "reasoning_content": "Hm, so" }),
        json!({ "reasoning_details": [{ "type": "reasoning.text", "text": "Hm, so" }] }),
        json!({ "reasoning_details": [{ "type": "reasoning.summary", "summary": "Hm, so" }] }),
        json!({ "reasoning": "Hm, so", "reasoning_details": [{ "text": "Hm, so" }] }),
        json!({ "content": [
            { "type": "thinking", "thinking": [{ "type": "text", "text": "Hm, so" }] },
        ] }),
        json!({ "content": "<think>Hm, so</think>" }),
    ];
    for shape in shapes {
        let answer = json!({ "content": "Because" });
        let reply = Reply::deltas(&[shape.clone(), answer], "stop");
        let expected = ("Hm, so".into(), "Because".into());
        assert_eq!(heard(Api::ChatCompletions, reply), expected, "{shape}");
    }
}

#[test]
fn claude_tells_its_thoughts() {
    let thinking = |text: &str| json!({ "type": "thinking", "thinking": text, "signature": "s" });
    let text = json!({ "type": "text", "text": "Because" });
    let blocks = [thinking("Hm"), thinking("So"), text];
    let expected = ("Hm\n\nSo".into(), "Because".into());
    assert_eq!(
        heard(Api::Claude, Reply::claude(&blocks, "end_turn")),
        expected
    );

    let model = FakeModel::start(vec![Reply::claude(&blocks, "end_turn")]);
    let mut brief = task(Api::Claude, &model, vec![ChatMessage::user("Why?")]);
    brief.model.thought = Some(Thought::At(Effort::Low));
    play(&brief, &Person::default()).unwrap();
    let sent = body(&model, 0);
    let expected = json!({ "type": "adaptive", "display": "summarized" });
    assert_eq!(sent["thinking"], expected);
    assert_eq!(sent["output_config"]["effort"], "low");
}

#[test]
fn openai_tells_its_thoughts_when_it_may() {
    let part = |text: &str| json!({ "type": "summary_text", "text": text });
    let thought = json!({
        "type": "reasoning", "id": "rs_1", "summary": [part("Hm"), part("So")],
    });
    let text = json!({ "type": "output_text", "text": "Because" });
    let answer = json!({ "type": "message", "id": "m1", "content": [text] });
    let refusal = "Your organization must be verified to generate reasoning summaries.";
    let refusal = json!({ "error": { "message": refusal, "code": "unsupported_value" } });
    let model = FakeModel::start(vec![
        Reply::responses(&[thought, answer.clone()]),
        Reply::status(400, &refusal.to_string()),
        Reply::responses(std::slice::from_ref(&answer)),
        Reply::responses(&[answer]),
    ]);
    let mut task = task(Api::Responses, &model, vec![ChatMessage::user("Why?")]);
    task.model.thought = Some(Thought::Usual);
    let told = |person: &Person| {
        assert_eq!(play(&task, person).unwrap().said, "Because");
        person.thoughts()
    };
    assert_eq!(told(&Person::default()), "Hm\n\nSo");
    assert_eq!(told(&Person::default()), "");
    assert_eq!(told(&Person::default()), "");
    let asked = |request: usize| body(&model, request)["reasoning"]["summary"].clone();
    assert_eq!([asked(0), asked(1)], ["auto", "auto"]);
    assert!(asked(2).is_null() && asked(3).is_null());
}
