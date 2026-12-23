use crate::sessions::tests::project::changing::Work;
use crate::sessions::tests::*;

#[test]
fn a_talk_goes_on_after_a_restart() {
    let folder = TestFolder::new("restart");
    let keys = MemoryKeys::default();
    let model = FakeModel::start(vec![
        Reply::answer(&["Hello", ", Ana"]),
        Reply::answer(&["You are Ana"]),
    ]);
    let app = App::start(folder.path().into(), &keys);
    assert!(app.welcome.sessions.is_empty() && app.welcome.models.is_empty());
    app.connect(&model);
    let session = app.new_session();
    app.say(session, " I am Ana ");
    app.wait_until(Activity::Done);
    app.quit();

    let app = App::start(folder.path().into(), &keys);
    assert_eq!(app.welcome.sessions[0].title, "Talk");
    assert_eq!(app.welcome.default_model, MODEL);
    let before = [user("I am Ana"), assistant("Hello, Ana")];
    assert_eq!(app.messages(session), before);
    app.say(session, "Who am I?");
    app.wait_until(Activity::Done);
    assert_eq!(app.messages(session).len(), 4);
    app.quit();

    let last: serde_json::Value =
        serde_json::from_str(&model.requests().last().unwrap().body).unwrap();
    let sent: Vec<&str> = last["messages"].as_array().unwrap()[1..]
        .iter()
        .map(|m| m["content"].as_str().unwrap())
        .collect();
    assert_eq!(sent, ["I am Ana", "Hello, Ana", "Who am I?"]);
    assert_eq!(last["model"], "fake-1");
}

#[test]
fn stopping_keeps_what_was_said_and_hangs_up() {
    let folder = TestFolder::new("stop");
    let endless = vec!["word "; 400];
    let model = FakeModel::start(vec![
        Reply::answer(&endless).slowly(Duration::from_millis(10)),
        Reply::answer(&endless).slowly(Duration::from_millis(10)),
    ]);
    let keys = MemoryKeys::default();
    let app = App::start(folder.path().into(), &keys);
    app.connect(&model);
    let session = app.new_session();
    app.say(session, "Talk");
    app.wait_until(Activity::Working);
    app.ask(ClientRequest::Interrupt(session));
    app.wait_until(Activity::Idle);
    let messages = app.messages(session);
    let Block::Text(said) = &messages[1].1[0] else {
        panic!("it said something");
    };
    assert!(said.starts_with("word") && said.len() < 1500);
    let end = Instant::now() + PATIENCE;
    while model.hung_up() == 0 {
        assert!(Instant::now() < end, "the model is still talking");
        thread::sleep(Duration::from_millis(10));
    }

    app.say(session, "Again");
    app.wait_until(Activity::Working);
    app.quit();
    let app = App::start(folder.path().into(), &keys);
    let after = app.messages(session);
    assert_eq!(after.len(), 4);
    assert!(matches!(&after[3].1[0], Block::Text(t) if t.starts_with("word")));
    app.quit();
}

#[test]
fn a_problem_is_explained_and_trying_again_replaces_it() {
    let folder = TestFolder::new("again");
    let model = FakeModel::start(vec![
        Reply::status(404, r#"{"error":{"message":"No such model"}}"#),
        Reply::answer(&["Now it works"]),
    ]);
    let app = App::start(folder.path().into(), &MemoryKeys::default());
    app.connect(&model);
    let session = app.new_session();
    app.say(session, "Hi");
    app.wait_until(Activity::Idle);
    let failed = app.messages(session);
    assert_eq!(notice(&failed), "Groq couldn't answer: No such model");
    app.retry(session);
    app.wait_until(Activity::Done);
    let expected = [user("Hi"), assistant("Now it works")];
    assert_eq!(app.messages(session), expected);
    app.quit();
}

#[test]
fn a_rejected_key_shows_up_in_the_talk_and_in_settings() {
    let folder = TestFolder::new("rejected");
    let model = FakeModel::start(vec![Reply::status(401, "{}")]);
    let app = App::start(folder.path().into(), &MemoryKeys::default());
    app.connect(&model);
    let session = app.new_session();
    app.say(session, "Hi");
    let status = app.wait_for(|event| match event {
        ServerEvent::Providers(list) => Some(list[0].status.clone()),
        _ => None,
    });
    assert_eq!(
        status,
        ProviderStatus::Failed("The key was rejected".into())
    );
    app.wait_until(Activity::Idle);
    assert!(notice(&app.messages(session)).contains("didn't accept the API key"));
    app.quit();
}

#[test]
fn without_a_key_it_says_what_to_do() {
    let folder = TestFolder::new("no-key");
    let app = App::start(folder.path().into(), &MemoryKeys::default());
    let session = app.new_session();
    app.say(session, "Hi");
    app.wait_for(|event| match event {
        ServerEvent::MessageStarted { message, .. } => {
            (message.role == Role::Assistant).then_some(())
        }
        _ => None,
    });
    assert!(notice(&app.messages(session)).contains("Add an API key"));
    app.quit();
}

#[test]
fn a_full_minute_only_delays_the_answer() {
    let folder = TestFolder::new("limit");
    let model = FakeModel::start(vec![
        Reply::status(429, "{}").header("x-ratelimit-reset-tokens: 1200ms"),
        Reply::answer(&["Here I am"]).header("x-ratelimit-limit-tokens: 6000"),
    ]);
    let app = App::start(folder.path().into(), &MemoryKeys::default());
    app.connect(&model);
    let session = app.new_session();
    app.say(session, "Hi");
    app.wait_until(Activity::LimitReached { seconds: 2 });
    app.wait_until(Activity::Done);
    assert_eq!(app.messages(session)[1], assistant("Here I am"));
    app.quit();
    let saved = std::fs::read_to_string(folder.path().join("providers.toml")).unwrap();
    assert!(saved.contains("tokens_per_minute = 6000"));
}

#[test]
fn a_lost_connection_is_shown_until_it_is_stopped() {
    let folder = TestFolder::new("offline");
    let model = FakeModel::start(Vec::new());
    let app = App::start(folder.path().into(), &MemoryKeys::default());
    app.connect(&model);
    model.close();
    let session = app.new_session();
    app.say(session, "Hi");
    app.wait_until(Activity::Offline);
    app.ask(ClientRequest::Interrupt(session));
    app.wait_until(Activity::Idle);
    assert_eq!(app.messages(session), [user("Hi")]);
    app.quit();
}

#[test]
fn a_model_without_tools_is_kept_to_chats() {
    let refusal = r#"{"error":{"message":"`tool calling` is not supported with this model"}}"#;
    let work = Work::new(
        "no-tools",
        vec![Reply::status(400, refusal), Reply::answer(&["Hello"])],
    );
    work.say(PermissionMode::default());
    let learned = work.app.wait_for(|event| match event {
        ServerEvent::Models { models, .. } => Some(!models[0].uses_tools),
        _ => None,
    });
    assert!(learned);
    work.app.wait_until(Activity::Idle);
    let first = notice(&work.app.messages(work.session)).to_owned();
    work.app.say(work.session, "Once more");
    let second = work.app.wait_for(|event| match event {
        ServerEvent::MessageStarted { message, .. } if message.role == Role::Assistant => {
            Some(message)
        }
        _ => None,
    });
    assert!(matches!(&second.blocks[0], Block::Notice(_)));
    assert!(first.contains("tools"), "{first}");
    assert_eq!(work.model.requests().len(), 1);

    let chat = work.app.new_session();
    work.app.say(chat, "Hi");
    work.app.wait_until(Activity::Done);
    assert_eq!(work.app.messages(chat)[1], assistant("Hello"));
    work.app.quit();
}

#[test]
fn an_app_that_looks_again_hears_how_long_it_has_been() {
    let folder = TestFolder::new("busy-for");
    let slow = Reply::answer(&["word "; 400]).slowly(Duration::from_millis(10));
    let model = FakeModel::start(vec![slow]);
    let app = App::start(folder.path().into(), &MemoryKeys::default());
    app.connect(&model);
    let session = app.new_session();
    app.say(session, "Talk");
    app.wait_until(Activity::Working);
    thread::sleep(Duration::from_millis(1100));
    app.ask(ClientRequest::OpenSession(session));
    let busy = app.wait_for(|event| match event {
        ServerEvent::SessionOpened { busy, .. } => Some(busy),
        _ => None,
    });
    assert!(busy.seconds >= 1 && busy.in_this_activity >= 1);
    app.quit();
}
