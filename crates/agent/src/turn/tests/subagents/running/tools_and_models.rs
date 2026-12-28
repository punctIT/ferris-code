use crate::turn::tests::subagents::running::*;

#[test]
fn an_agent_has_only_its_own_tools() {
    let bench = Bench::new("agent-tools", &[]);
    let model = FakeModel::start(vec![
        Reply::calls(&[], &[errand("explore", "Look")]),
        Reply::answer(&["It looks"]),
        Reply::answer(&["Ok"]),
    ]);
    let tries = [
        edit("sum.txt", "5", "4"),
        errand("general", "Do it"),
        errand("general", "Do it too"),
    ];
    model.reply_to(&asked_to("Look"), Reply::calls(&[], &tries));
    model.reply_to(&asked_to("Look"), Reply::answer(&["Nothing"]));
    play(&leading(&bench, &model), &bench.person).unwrap();
    assert_eq!(bench.text("app/sum.txt").as_deref(), Some("2 + 2 = 5\n"));
    let last = asked_of(&model, "Look")[1];
    let said = body(&model, last)["messages"].to_string();
    assert!(said.contains("There is no tool named edit_file."));
    assert_eq!(
        said.matches("There is no tool named spawn_agent.").count(),
        2
    );
    assert_eq!(bench.person.crew.hired.lock().unwrap().len(), 1);
}

#[test]
fn an_agent_that_changes_files_asks_like_everyone_else() {
    let bench = Bench::new("agent-general", &[AskReply::AllowOnce]);
    let task = "Fix the sum";
    let model = FakeModel::start(vec![
        Reply::calls(&[], &[errand("general", task)]),
        Reply::answer(&["It fixes it"]),
        Reply::calls(&[], &[edit("sum.txt", "4", "3")]),
        Reply::answer(&["Ok"]),
    ]);
    let changes = [read("sum.txt"), edit("sum.txt", "5", "4")];
    model.reply_to(&asked_to(task), Reply::calls(&[], &changes));
    model.reply_to(&asked_to(task), Reply::answer(&["Fixed"]));
    play(&leading(&bench, &model), &bench.person).unwrap();
    assert_eq!(bench.text("app/sum.txt").as_deref(), Some("2 + 2 = 4\n"));
    assert_eq!(bench.asked().len(), 1);
    let first = asked_of(&model, task)[0];
    let brief = body(&model, first)["messages"][0]["content"].to_string();
    assert!(brief.contains("Change only") && brief.contains("Use tabs."));
    let [_, own] = &results(&bench.person)[..] else {
        panic!("an agent and an edit");
    };
    assert!(reports(&bench.person)[0].ends_with("\nFixed"));
    assert!(own.1 && own.0.contains("Read this file"));
    assert_eq!(bench.kit.journal.turns(), [(1, 1)]);
}

#[test]
fn an_agent_can_work_with_another_model_than_the_one_who_sent_it() {
    let bench = Bench::new("agent-models", &[]);
    let model = FakeModel::start(vec![
        Reply::calls(
            &[],
            &[
                errand("explore", "Look here"),
                errand("general", "Look there"),
                errand("explore", "Look everywhere"),
            ],
        ),
        Reply::answer(&["Seen"]),
    ]);
    let elsewhere = FakeModel::start(Vec::new());
    elsewhere.reply_to(&asked_to("Look here"), Reply::answer(&["Here"]));
    elsewhere.reply_to(&asked_to("Look everywhere"), Reply::answer(&["There"]));
    let task = leading(&bench, &model);
    let mut other = task.model.clone();
    other.endpoint.base_url = elsewhere.url();
    other.endpoint.key = Some(Key::new("key_of_the_other"));
    other.name = "gemini-4-neon".into();
    other.thought = Some(Thought::Off);
    let kinds = [
        (SubagentKind::Explore, Some(other)),
        (SubagentKind::General, None),
    ];
    *bench.person.crew.models.lock().unwrap() = kinds.into();
    let outcome = play(&task, &bench.person).unwrap();
    assert_eq!(outcome.said, "Seen");
    assert_eq!(
        results(&bench.person),
        [
            ("Here".into(), false),
            ("This model is away.".into(), true),
            ("There".into(), false)
        ]
    );
    assert_eq!(model.requests().len(), 2);
    let requests = elsewhere.requests();
    assert_eq!(requests.len(), 2);
    for (i, request) in requests.iter().enumerate() {
        assert!(!request.body.contains("claude-opus-5-6"));
        assert_eq!(body(&elsewhere, i)["model"], "gemini-4-neon");
        assert!(format!("{request:?}").contains("key_of_the_other"));
        assert!(!format!("{request:?}").contains("key_test"));
    }
}

#[test]
fn plan_mode_sends_only_the_ones_who_look() {
    let bench = Bench::new("agent-plan", &[]);
    bench.kit.permissions.set_mode(PermissionMode::Plan);
    let model = FakeModel::start(vec![
        Reply::calls(
            &[],
            &[errand("general", "Fix it"), errand("explore", "Look")],
        ),
        Reply::answer(&["Seen"]),
        Reply::answer(&["Ok"]),
    ]);
    play(&leading(&bench, &model), &bench.person).unwrap();
    let results = results(&bench.person);
    assert!(results[0].1 && results[0].0.contains("plan mode"));
    assert_eq!(results[1], ("Seen".into(), false));
}

#[test]
fn an_agent_from_a_file_works_as_the_file_says() {
    let home = TestFolder::new("agent-own-home");
    let agent = |file: &str, text: &str| home.write(&format!(".claude/agents/{file}"), text);
    agent(
        "reviewer.md",
        "---\ndescription: Reviews\ntools: Read, Grep\nmodel: opus\n---\nBe strict.",
    );
    agent(
        "web.md",
        "---\ndescription: Surfs\ntools: DrawPicture\n---\n",
    );
    let own = OwnAgents::find(None, Some(home.path()));
    let bench = Bench::new("agent-own", &[]);
    let (name, mut input) = errand("Reviewer", "Look at the sum");
    input["model"] = json!("groq");
    let asked = (name, input);
    let model = FakeModel::start(vec![
        Reply::calls(
            &[],
            &[asked, errand("web", "Search"), errand("boss", "Command")],
        ),
        Reply::answer(&["It is wrong"]),
        Reply::answer(&["Ok"]),
    ]);
    play(&leading_with(&bench, &model, own), &bench.person).unwrap();
    let results = results(&bench.person);
    assert_eq!(results[0], ("It is wrong".into(), false));
    assert!(results[1].1 && results[1].0.contains("can't work here"));
    let known = "There is no agent boss. There are: explore, general, reviewer.";
    assert_eq!(results[2], (known.into(), true));

    let offered = tools_in(&model, 0);
    let sends = offered.iter().position(|name| name == "spawn_agent");
    let sends = &body(&model, 0)["tools"][sends.unwrap()]["function"];
    let kinds = &sends["parameters"]["properties"]["kind"]["enum"];
    assert_eq!(*kinds, json!(["explore", "general", "reviewer"]));
    assert_eq!(tools_in(&model, 1), ["search", "read_file", "tell_agent"]);
    let brief = body(&model, 1)["messages"][0]["content"].clone();
    assert!(brief.as_str().unwrap().ends_with("Be strict."));
    let hired = bench.person.crew.hired.lock().unwrap();
    assert_eq!(hired[0].errand.kind, SubagentKind::Own("reviewer".into()));
    assert_eq!(hired[0].errand.model.as_deref(), Some("opus"));
    assert_eq!(hired[0].errand.asked_model.as_deref(), Some("groq"));
}
