use crate::sessions::tests::*;

#[test]
fn a_project_is_read_and_the_steps_are_kept() {
    let folder = TestFolder::new("hub-project");
    folder.write("app/AGENTS.md", "Always say please.");
    folder.write(
        "app/src/settings.rs",
        "const FILE: &str = \"settings.toml\";",
    );
    let model = FakeModel::start(vec![
        Reply::calls(
            &["Let me look."],
            &[("search", serde_json::json!({ "pattern": "settings" }))],
        ),
        Reply::answer(&["In ", "settings.toml"]),
        Reply::answer(&["Yes"]),
    ]);
    let keys = MemoryKeys::default();
    let app = App::start(folder.path().join("data"), &keys);
    app.connect(&model);
    let session = app.new_project(folder.path().join("app"));
    app.say(session, "Where are the settings?");
    app.wait_until(Activity::Done);
    let messages = app.messages(session);
    let blocks = &messages[1].1;
    assert_eq!(blocks[0], Block::Text("Let me look.".into()));
    assert_eq!(blocks[2], Block::Text("In settings.toml".into()));
    assert_eq!(tools(&messages), [("settings".into(), ToolStatus::Passed)]);
    app.quit();

    let app = App::start(folder.path().join("data"), &keys);
    assert_eq!(app.messages(session), messages);
    app.say(session, "Sure?");
    app.wait_until(Activity::Done);
    app.quit();
    let last: serde_json::Value =
        serde_json::from_str(&model.requests().last().unwrap().body).unwrap();
    let roles: Vec<&str> = last["messages"]
        .as_array()
        .unwrap()
        .iter()
        .map(|m| m["role"].as_str().unwrap())
        .collect();
    let expected = ["system", "user", "assistant", "tool", "assistant", "user"];
    assert_eq!(roles, expected);
    let start = last["messages"][0]["content"].as_str().unwrap();
    assert!(start.ends_with("Always say please."));
}

#[test]
fn a_look_outside_waits_for_a_yes() {
    let folder = TestFolder::new("hub-outside");
    folder.write("app/a.txt", "inside");
    folder.write("notes.txt", "outside");
    let model = FakeModel::start(vec![
        read("../notes.txt"),
        read("../notes.txt"),
        Reply::answer(&["Read it"]),
        read("../notes.txt"),
        Reply::answer(&["Again"]),
        read("../app-two"),
    ]);
    let app = App::start(folder.path().join("data"), &MemoryKeys::default());
    app.connect(&model);
    let session = app.new_project(folder.path().join("app"));
    app.say(session, "Look");
    let first = app.wait_for_ask();
    app.wait_until(Activity::NeedsInput);
    app.ask(ClientRequest::OpenSession(session));
    let waiting = app.wait_for(|event| match event {
        ServerEvent::SessionOpened { asks, .. } => Some(asks),
        _ => None,
    });
    assert_eq!(waiting, std::slice::from_ref(&first));
    let reply = |ask: &Ask, reply: AskReply| {
        app.ask(ClientRequest::Reply {
            session,
            ask: ask.id,
            reply,
        });
    };
    reply(&first, AskReply::Deny { why: None });
    reply(&first, AskReply::AllowOnce);
    let second = app.wait_for_ask();
    assert_ne!(first.id, second.id);
    reply(&second, AskReply::AllowInSession);
    app.wait_until(Activity::Done);
    app.say(session, "Once more");
    app.wait_until(Activity::Done);
    let statuses: Vec<ToolStatus> = tools(&app.messages(session))
        .into_iter()
        .map(|(_, status)| status)
        .collect();
    use ToolStatus::{Denied, Passed};
    assert_eq!(statuses, [Denied, Passed, Passed]);

    app.say(session, "And there?");
    app.wait_for_ask();
    app.ask(ClientRequest::Interrupt(session));
    app.wait_until(Activity::Idle);
    let last = tools(&app.messages(session)).pop().unwrap();
    assert_eq!(last.1, Denied);
    app.quit();
}

#[test]
fn trying_again_goes_on_from_the_last_step() {
    let folder = TestFolder::new("hub-go-on");
    folder.write("app/a.txt", "inside");
    let model = FakeModel::start(vec![
        read("a.txt"),
        Reply::status(404, r#"{"error":{"message":"Gone"}}"#),
        Reply::answer(&["It says inside"]),
    ]);
    let app = App::start(folder.path().join("data"), &MemoryKeys::default());
    app.connect(&model);
    let session = app.new_project(folder.path().join("app"));
    app.say(session, "Read it");
    app.wait_until(Activity::Idle);
    assert!(notice(&app.messages(session)).contains("Gone"));
    app.retry(session);
    app.wait_until(Activity::Done);
    let messages = app.messages(session);
    assert_eq!(messages.len(), 2);
    assert_eq!(tools(&messages), [("a.txt".into(), ToolStatus::Passed)]);
    assert_eq!(messages[1].1.len(), 2);
    app.quit();
    assert_eq!(model.requests().len(), 3);
}

#[test]
fn a_command_starts_a_skill() {
    let folder = TestFolder::new("hub-skill");
    folder.write(
        "data/home/.claude/skills/explain/SKILL.md",
        "---\ndescription: Explains a file\n---\nExplain $0 to a child.",
    );
    folder.write("app/.claude/commands/fix.md", "Fix $ARGUMENTS.");
    let model = FakeModel::start(vec![Reply::answer(&["Fine"]), Reply::answer(&["Sure"])]);
    let app = App::start(folder.path().join("data"), &MemoryKeys::default());
    app.connect(&model);
    let project = folder.path().join("app");
    let list = |folder: Option<String>| {
        app.ask(ClientRequest::ReadPrompts(folder));
        app.wait_for(|event| match event {
            ServerEvent::PromptsRead { prompts, .. } => Some(prompts.skills),
            _ => None,
        })
    };
    let names = |folder| list(folder).into_iter().map(|s| s.name).collect::<Vec<_>>();
    let path = project.display().to_string();
    assert_eq!(names(Some(path.clone())), ["explain"]);
    let session = app.new_project(project);
    assert_eq!(names(Some(path)), ["explain", "fix", "studio"]);
    assert_eq!(names(None), ["explain"]);

    app.say(session, "/explain a.rs");
    app.wait_until(Activity::Done);
    app.say(session, "/usr/bin is a folder");
    app.wait_until(Activity::Done);
    let messages = app.messages(session);
    assert_eq!(messages[0].1, [Block::Text("/explain a.rs".into())]);
    app.quit();
    let last: serde_json::Value =
        serde_json::from_str(&model.requests().last().unwrap().body).unwrap();
    let said = |i: usize| last["messages"][i]["content"].as_str().unwrap();
    assert!(said(0).contains("- explain: Explains a file\n- fix: Fix"));
    assert!(said(0).contains("- studio: Ferris Studio."));
    assert!(said(1).starts_with("/explain a.rs\n\n["));
    assert!(said(1).contains("Explain a.rs to a child."));
    assert_eq!(said(3), "/usr/bin is a folder");
}
