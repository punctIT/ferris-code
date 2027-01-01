use crate::turn::tests::subagents::shared_tasks::*;

#[test]
fn the_main_agent_hears_what_was_left_undone() {
    let bench = Bench::new("share-failed", &[]);
    let tasks = json!({ "agents": 1, "tasks": [
        "Page", { "task": "Check", "after": [1] }, "Style",
    ]});
    let model = FakeModel::start(vec![
        Reply::calls(&[], &[share(tasks)]),
        Reply::answer(&["The page failed"]),
    ]);
    model.reply_to(&told("Page"), Reply::answer(&["FAILED: no template"]));
    model.reply_to(&told("Style"), Reply::answer(&["Made style.css"]));
    play(&leading(&bench, &model), &bench.person).unwrap();
    assert_eq!(states(&bench.person), [Failed, Waits, Ended]);
    let news = &results(&bench.person)[0].0;
    assert!(news.contains("FAILED: Page]\nFAILED: no template"));
    assert!(news.contains("Not done: 2 \"Check\", after 1."));
    let hired = bench.person.crew.hired.lock().unwrap();
    assert_eq!(tasks_of(&hired[0]), ["Page", "Style"]);
}

#[test]
fn the_user_can_speak_while_the_list_is_worked_on() {
    let bench = Bench::new("share-spoken", &[]);
    let tasks = json!({ "agents": 1, "tasks": ["Page", "Style"] });
    let model = FakeModel::start(vec![
        Reply::calls(&[], &[share(tasks)]),
        Reply::answer(&["The page is there"]),
        Reply::answer(&["All done"]),
    ]);
    model.reply_to(&told("Page"), Reply::answer(&["Made page.html"]));
    let slow = Reply::answer(&["Made", " style.css"]).slowly(Duration::from_millis(80));
    model.reply_to(&told("Style"), slow);
    says(&bench.person, 1, 1, "How far are they?");
    let outcome = play(&leading(&bench, &model), &bench.person).unwrap();
    assert_eq!(outcome.said, "All done");
    assert!(
        results(&bench.person)[0]
            .0
            .contains("The shared list has 2 tasks")
    );
    let last = reports(&bench.person).pop().unwrap();
    assert!(last.contains("Made style.css"));
}

#[test]
fn a_list_from_before_goes_on() {
    let bench = Bench::new("share-again", &[]);
    let model = FakeModel::start(vec![
        Reply::calls(&[], &[share(json!({}))]),
        Reply::answer(&["Ok"]),
    ]);
    model.reply_to(&told("Style"), Reply::answer(&["Made style.css"]));
    let task = |number, text: &str, state| TeamTask {
        number,
        text: text.into(),
        state,
        ..TeamTask::default()
    };
    let known = vec![task(1, "Page", Ended), task(2, "Style", Free)];
    let mut leads = bench.task(&model);
    let crew = Members::new(None, None, OwnAgents::default()).with_a_list(known);
    leads.tools = leads.tools.map(|tools| tools.leading(crew));
    play(&leads, &bench.person).unwrap();
    let news = &results(&bench.person)[0].0;
    assert!(news.contains("[Task 2, by \"Agent 1\": Style]\nMade style.css"));
    assert!(!news.contains("Page"));
}

#[test]
fn nobody_works_before_the_plan_is_approved() {
    let bench = Bench::new("share-plan", &[AskReply::AllowOnce]);
    bench.kit.permissions.set_mode(PermissionMode::Plan);
    let work = || share(json!({ "tasks": ["Page"] }));
    let plan = (
        "propose_plan",
        json!({ "plan": "# A shop\n\nOne agent makes the page" }),
    );
    let model = FakeModel::start(vec![
        Reply::calls(&[], &[errand("explore", "Build it")]),
        Reply::calls(&[], &[work(), write("a.txt", "a")]),
        Reply::calls(&[], &[plan]),
        Reply::calls(&[], &[work()]),
        Reply::answer(&["Ok"]),
    ]);
    model.reply_to(&told("Page"), Reply::answer(&["Made page.html"]));
    let mut leads = leading(&bench, &model);
    let permissions = &bench.kit.permissions;
    let crew = Some(&Members::default()).cloned();
    let skills = Skills::default();
    let asked = "start 2 agents that make a shop, but plan first";
    let whole =
        crate::context::user_message::whole(asked, &skills, crew.as_ref(), 8000, permissions);
    let whole = whole.unwrap();
    assert!(whole.contains("plan mode is on") && !whole.contains("start them now"));
    leads.history = vec![ChatMessage::user(whole)];
    play(&leads, &bench.person).unwrap();
    let results = results(&bench.person);
    let failed: Vec<bool> = results.iter().map(|(_, failed)| *failed).collect();
    assert_eq!(failed, [true, true, true, false, false]);
    assert!(results[0].0.starts_with("Not started. Plan mode is on"));
    assert!(results[1].0.contains("Put these tasks in your plan"));
    assert!(results[3].0.contains("The agents of the plan start now"));
    assert!(results[4].0.contains("Made page.html"));
    assert_eq!(names(&bench.person), ["Agent 1"]);
    let offered = |request| tools_in(&model, request).contains(&"share_tasks".to_owned());
    assert!(!offered(0) && offered(3));
    assert!(bench.text("app/a.txt").is_none());
}

#[test]
fn the_main_agent_can_answer_while_the_list_is_worked_on() {
    let bench = Bench::new("share-asks-main", &[]);
    let model = FakeModel::start(vec![
        Reply::calls(&[], &[share(json!({ "tasks": ["Page"] }))]),
        Reply::answer(&["Make it blue"]),
        Reply::answer(&["All done"]),
    ]);
    let asks = json!({ "to": "main", "text": "Which color?", "needs_answer": true });
    let asked = Reply::calls(&[], &[("tell_agent", asks)]);
    model.reply_to(&told("Page"), asked);
    model.reply_to(&told("Page"), Reply::answer(&["I wait"]));
    model.reply_to(&told("Page"), Reply::answer(&["It is blue"]));
    let outcome = play(&leading(&bench, &model), &bench.person).unwrap();
    assert_eq!(outcome.said, "All done");
    let list = list(&bench.person);
    assert_eq!(list[0].result.as_deref(), Some("It is blue"));
}

#[test]
fn a_question_nobody_can_answer_holds_no_one() {
    let bench = Bench::new("share-no-answer", &[]);
    let model = FakeModel::start(vec![
        Reply::calls(&[], &[share(json!({ "tasks": ["Page"] }))]),
        Reply::answer(&[""]),
        Reply::answer(&[""]),
        Reply::answer(&["Ok"]),
        Reply::answer(&["Ok"]),
    ]);
    let asks = json!({ "to": "main", "text": "Which color?", "needs_answer": true });
    let asked = Reply::calls(&[], &[("tell_agent", asks)]);
    model.reply_to(&told("Page"), asked);
    model.reply_to(&told("Page"), Reply::answer(&["I chose green"]));
    play(&leading(&bench, &model), &bench.person).unwrap();
    assert_eq!(states(&bench.person), [Ended]);
}
