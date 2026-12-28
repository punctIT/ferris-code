use crate::turn::tests::*;

#[test]
fn it_waits_when_the_minute_is_used_up() {
    let (result, person, _model) = ask(vec![
        Reply::status(429, "{}").header("x-ratelimit-reset-tokens: 20ms"),
        Reply::answer(&["Later"]),
    ]);
    assert!(result.is_ok());
    let first = person.seen_apart_from_filling().remove(0);
    assert!(matches!(first, Progress::LimitReached(wait) if (15..=21).contains(&wait.as_millis())));
    assert_eq!(person.heard(), "Later");
}

#[test]
fn it_does_not_wait_for_tomorrow() {
    let reply = Reply::status(429, "{}").header("retry-after: 7200");
    let (result, person, _model) = ask(vec![reply]);
    let wait = Some(Duration::from_secs(7200));
    assert_eq!(result, Err(Failure::LimitReached { wait }));
    assert!(person.seen_apart_from_filling().is_empty());
}

#[test]
fn less_is_sent_when_it_was_too_much() {
    let long = "x".repeat(6000);
    let history = vec![
        ChatMessage::user(&long),
        ChatMessage::assistant(&long),
        ChatMessage::user("And now?"),
    ];
    let model = FakeModel::start(vec![Reply::status(413, "{}"), Reply::answer(&["Fits"])]);
    assert!(
        play(
            &task(Api::ChatCompletions, &model, history),
            &Person::default()
        )
        .is_ok()
    );
    let sizes: Vec<usize> = model.requests().iter().map(|r| r.body.len()).collect();
    assert!(sizes[0] > 12_000 && sizes[1] < 1000);

    let model = FakeModel::start(vec![Reply::status(413, "{}")]);
    let task = task(Api::ChatCompletions, &model, vec![ChatMessage::user(&long)]);
    let result = play(&task, &Person::default());
    assert_eq!(result, Err(Failure::TooLarge { most: None }));
    assert_eq!(model.requests().len(), 1);
}

#[test]
fn the_window_a_model_tells_is_used_and_remembered() {
    let says = r#"{"error":{"message":"This model's maximum context length is 3000 tokens."}}"#;
    let long = "x".repeat(6000);
    let history = vec![
        ChatMessage::user(&long),
        ChatMessage::assistant(&long),
        ChatMessage::user("And now?"),
    ];
    let model = FakeModel::start(vec![Reply::status(400, says), Reply::answer(&["Fits"])]);
    let person = Person::default();
    let task = task(Api::ChatCompletions, &model, history);
    assert!(play(&task, &person).is_ok());
    assert_eq!(model.requests().len(), 2);
    let seen = person.seen();
    assert!(seen.contains(&Progress::WindowIs(3000)));
    let filled = |p: &Progress| matches!(p, Progress::Filled(share) if *share > 0.0);
    assert!(seen.iter().any(filled));
}
