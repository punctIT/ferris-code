use crate::turn::tests::*;

#[test]
fn an_answer_arrives_in_pieces() {
    let reply = Reply::answer(&["Hello", ", ", "world"]).header("x-ratelimit-limit-tokens: 8000");
    let (result, person, model) = ask(vec![reply]);
    let outcome = result.unwrap();
    assert!(outcome.halt.is_none());
    assert_eq!(person.heard(), "Hello, world");
    assert!(matches!(person.seen()[0], Progress::Filled(_)));
    let seen = person.seen_apart_from_filling();
    assert_eq!(seen[0], Progress::Thinking);
    let limits = vec![Limit {
        of: LimitOf::TokensPerMinute,
        most: 8000,
        left: 8000,
        full_in: 60,
    }];
    assert_eq!(seen[1], Progress::Limits(limits));
    let said = Progress::Said(ChatMessage::assistant("Hello, world"));
    assert_eq!(seen.last(), Some(&said));
    let request = &model.requests()[0];
    assert_eq!(request.header("authorization"), Some("Bearer key_test"));
    let body = body(&model, 0);
    assert_eq!(
        body["messages"][0],
        json!({ "role": "user", "content": "Hi" })
    );
    assert_eq!(body["stream"], true);
    assert_eq!(body["tools"], Value::Null);
}

#[test]
fn a_broken_answer_starts_over() {
    let (result, person, model) = ask(vec![
        Reply::broken(&["Half an"]),
        Reply::status(503, ""),
        Reply::answer(&["All of it"]),
    ]);
    assert!(result.is_ok());
    assert_eq!(person.heard(), "All of it");
    assert!(person.seen().contains(&Progress::StartedOver));
    assert_eq!(model.requests().len(), 3);
}

#[test]
fn it_gives_up_after_a_few_broken_answers() {
    let (result, person, model) = ask(vec![
        Reply::broken(&["one"]),
        Reply::broken(&["two"]),
        Reply::broken(&["three"]),
        Reply::answer(&["never asked for"]),
    ]);
    assert_eq!(result, Err(Failure::Cut));
    assert_eq!(person.heard(), "three");
    assert_eq!(model.requests().len(), 3);
}

#[test]
fn it_keeps_trying_while_nobody_answers() {
    let model = FakeModel::start(Vec::new());
    model.close();
    let person = Person::default();
    let task = task(Api::ChatCompletions, &model, vec![ChatMessage::user("Hi")]);
    let provider = Provider::new().unwrap();
    runtime().block_on(async {
        let run = run(&provider, &task, FAST, &person);
        tokio::pin!(run);
        let end = tokio::time::Instant::now() + Duration::from_secs(9);
        while person.seen_apart_from_filling().len() < 2 && tokio::time::Instant::now() < end {
            tokio::select! {
                _ = &mut run => panic!("it gave up"),
                () = tokio::time::sleep(Duration::from_millis(5)) => {}
            }
        }
    });
    let seen = person.seen_apart_from_filling();
    assert_eq!(seen[..2], [Progress::Offline, Progress::Offline]);
}

#[test]
fn silence_is_asked_about_once_more() {
    let folder = project("turn-silence");
    let silent = || Reply::answer(&[]);
    let replies = vec![silent(), Reply::answer(&["Here"]), silent()];
    let (result, model) = work(&folder, replies, &Person::default());
    let outcome = result.unwrap();
    assert_eq!((outcome.said.as_str(), outcome.halt), ("Here", None));
    assert_eq!(model.requests().len(), 2);

    let (result, model) = work(&folder, vec![silent(), silent()], &Person::default());
    assert_eq!(result.unwrap().halt, Some(Halt::SaidNothing));
    assert_eq!(model.requests().len(), 2);
}

#[test]
fn a_call_the_provider_could_not_read_is_asked_for_again() {
    let bad = r#"{"error":{"message":"Failed to call a function","code":"tool_use_failed"}}"#;
    let (result, person, _) = ask(vec![Reply::status(400, bad), Reply::answer(&["Better"])]);
    assert!(result.is_ok());
    assert_eq!(person.heard(), "Better");
}

#[test]
fn a_rejected_key_is_not_tried_again() {
    let (result, _, model) = ask(vec![Reply::status(401, "{}")]);
    assert_eq!(result, Err(Failure::KeyRejected));
    assert_eq!(model.requests().len(), 1);
}
