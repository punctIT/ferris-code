use common::ToolOutput;

use crate::turn::tests::*;

const NOTES: &str = "## Next\n- Write the parser";

fn long_talk() -> Vec<ChatMessage> {
    vec![
        ChatMessage::user(format!("Old question {}", "x".repeat(3000))),
        ChatMessage::assistant(format!("Old answer {}", "y".repeat(3000))),
        ChatMessage::user("And now?"),
    ]
}

fn small_task(model: &FakeModel, history: Vec<ChatMessage>) -> Task {
    let mut task = task(Api::ChatCompletions, model, history);
    task.model.budget = Budget::of(2000);
    task
}

fn said(person: &Person) -> Vec<ChatMessage> {
    let seen = person.seen().into_iter();
    let said = seen.filter_map(|progress| match progress {
        Progress::Said(message) => Some(message),
        _ => None,
    });
    said.collect()
}

fn summaries(person: &Person) -> Vec<(ToolStatus, ToolOutput)> {
    let seen = person.seen().into_iter();
    let calls = seen.filter_map(|progress| match progress {
        Progress::ToolStarted(call) | Progress::ToolChanged(call) => {
            (call.kind == ToolKind::Summary).then_some((call.status, call.output))
        }
        _ => None,
    });
    calls.collect()
}

#[test]
fn a_long_talk_goes_on_from_notes() {
    let model = FakeModel::start(vec![Reply::answer(&[NOTES]), Reply::answer(&["Go on"])]);
    let person = Person::default();
    let outcome = play(&small_task(&model, long_talk()), &person).unwrap();
    assert_eq!((outcome.halt, outcome.context), (None, Some(50)));
    assert_eq!(person.heard(), "Go on");

    let asked = body(&model, 0)["messages"].to_string();
    assert!(asked.contains("Old question") && asked.contains("Old answer"));
    assert!(!asked.contains("And now?"));
    let sent = body(&model, 1)["messages"].as_array().unwrap().clone();
    assert_eq!(sent.len(), 1);
    let asked = sent[0]["content"].as_str().unwrap();
    assert!(asked.contains(NOTES) && asked.ends_with("\n\nAnd now?"));

    let said = said(&person);
    assert!(matches!(said[0], ChatMessage::Summary { .. }));
    let rest = [
        ChatMessage::user("And now?"),
        ChatMessage::assistant("Go on"),
    ];
    assert_eq!(said[1..], rest);
    let shown = [
        (ToolStatus::Running, ToolOutput::None),
        (ToolStatus::Passed, ToolOutput::Markdown(NOTES.into())),
    ];
    assert_eq!(summaries(&person), shown);
}

#[test]
fn the_answer_comes_even_when_the_notes_fail() {
    let refused = || Reply::status(400, r#"{"error":{"message":"No"}}"#);
    for failed in [refused(), Reply::answer(&[" "])] {
        let model = FakeModel::start(vec![failed, Reply::answer(&["Go on"])]);
        let person = Person::default();
        play(&small_task(&model, long_talk()), &person).unwrap();
        assert_eq!(person.heard().trim(), "Go on");
        assert_eq!(summaries(&person)[1].0, ToolStatus::Denied);
        assert_eq!(said(&person), [ChatMessage::assistant("Go on")]);
        let sent = body(&model, 1)["messages"].as_array().unwrap().clone();
        assert_eq!(sent[0]["content"], "And now?");
    }
}

#[test]
fn a_long_turn_is_summed_up_on_the_way() {
    let folder = project("summarize-turn");
    let words = "w".repeat(6500);
    let step = |i: usize| {
        let input = json!({ "pattern": format!("settings{i}") });
        Reply::calls(&[&words], &[("search", input)])
    };
    let person = Person::default();
    let (result, model) = work(
        &folder,
        vec![
            step(0),
            step(1),
            step(2),
            Reply::answer(&[NOTES]),
            Reply::answer(&["Done"]),
        ],
        &person,
    );
    assert_eq!(result.unwrap().halt, None);
    let asked = body(&model, 3);
    assert_eq!(asked["tools"], Value::Null);
    let told = asked["messages"].to_string();
    assert!(told.contains("settings1") && !told.contains("settings2"));
    let sent = body(&model, 4)["messages"].as_array().unwrap().clone();
    let roles: Vec<&str> = sent.iter().map(|m| m["role"].as_str().unwrap()).collect();
    assert_eq!(roles, ["user", "assistant", "tool"]);
    assert!(sent[0]["content"].as_str().unwrap().ends_with("\n\nLook"));
    assert!(sent[1].to_string().contains("settings2"));
}

#[test]
fn the_user_can_ask_for_notes_at_any_time() {
    let compact = |replies: Vec<Reply>, person: &Person| {
        let model = FakeModel::start(replies);
        let task = task(Api::ChatCompletions, &model, long_talk());
        let provider = Provider::new().unwrap();
        runtime().block_on(compact(&provider, &task, FAST, person))
    };
    let person = Person::default();
    let outcome = compact(vec![Reply::answer(&[NOTES])], &person).unwrap();
    assert!(outcome.halt.is_none() && outcome.context.unwrap() < 1000);
    let [ChatMessage::Summary { content }] = &said(&person)[..] else {
        panic!("only the summary is said");
    };
    for kept in ["> Old question", "> Old answer", "> And now?", NOTES] {
        assert!(content.contains(kept), "{kept}");
    }
    assert_eq!(person.heard(), "");

    let person = Person::default();
    let result = compact(vec![Reply::status(401, "{}")], &person);
    assert_eq!(result, Err(Failure::KeyRejected));
    assert_eq!(summaries(&person)[1].0, ToolStatus::Denied);
    let result = compact(vec![Reply::answer(&[""])], &person);
    assert_eq!(result.unwrap().halt, Some(Halt::SaidNothing));
}

#[test]
fn notes_of_a_model_that_cannot_go_on_are_not_kept() {
    let model = FakeModel::start(vec![
        Reply::answer(&[NOTES]),
        Reply::status(400, r#"{"error":{"message":"No"}}"#),
    ]);
    let person = Person::default();
    assert!(play(&small_task(&model, long_talk()), &person).is_err());
    assert_eq!(said(&person), []);
}
