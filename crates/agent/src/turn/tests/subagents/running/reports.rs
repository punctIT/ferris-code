use crate::turn::tests::subagents::running::*;

#[test]
fn only_the_report_of_an_agent_comes_back() {
    let bench = Bench::new("agent-explore", &[]);
    let task = "Find the sum";
    let model = FakeModel::start(vec![
        Reply::calls(&[], &[errand("explore", task)]),
        Reply::answer(&["It looks"]),
        Reply::answer(&["Found"]),
    ]);
    model.reply_to(
        &asked_to(task),
        Reply::calls(&["Reading"], &[read("sum.txt")]),
    );
    model.reply_to(&asked_to(task), Reply::answer(&["It is in sum.txt:1"]));
    let outcome = play(&leading(&bench, &model), &bench.person).unwrap();
    assert_eq!((outcome.said.as_str(), outcome.halt), ("Found", None));
    let [(started, false)] = &results(&bench.person)[..] else {
        panic!("one result");
    };
    assert!(started.starts_with(AT_WORK));
    let [report] = &reports(&bench.person)[..] else {
        panic!("one report");
    };
    assert!(report.contains("not from the user"));
    assert!(report.ends_with("[Report of \"Find the sum\"]\nIt is in sum.txt:1"));

    let looking = [
        "list_files",
        "search",
        "read_file",
        "read_web_page",
        "tell_agent",
    ];
    let its = asked_of(&model, task);
    assert_eq!(its.len(), 2);
    assert_eq!(tools_in(&model, its[0]), looking);
    assert!(tools_in(&model, 0).contains(&"spawn_agent".into()));
    let sent = body(&model, its[0])["messages"].clone();
    assert_eq!(sent.as_array().unwrap().len(), 2);
    assert_eq!(sent[1]["content"], task);
    let last = body(&model, 4)["messages"].clone();
    let last = last.as_array().unwrap();
    assert_eq!(last.last().unwrap()["role"], "user");
    assert_eq!(last.last().unwrap()["content"], report.as_str());
    assert!(!last.iter().any(|m| m.to_string().contains("2 + 2")));

    let hired = bench.person.crew.hired.lock().unwrap();
    let seen = hired[0].seen.lock().unwrap();
    let used = seen.iter().filter(|p| matches!(p, Progress::Used(_)));
    assert_eq!(used.count(), 2);
    assert!(matches!(&*hired[0].result.lock().unwrap(), Some(Ok(_))));
}

#[test]
fn a_report_is_kept_even_when_the_main_agent_fails() {
    let bench = Bench::new("agent-outlives", &[]);
    let model = FakeModel::start(vec![
        Reply::calls(&[], &[errand("explore", "Look.")]),
        Reply::status(401, "{}"),
    ]);
    slowly(&model, "Look.", 30);
    let result = play(&leading(&bench, &model), &bench.person);
    assert_eq!(result, Err(Failure::KeyRejected));
    assert!(reports(&bench.person)[0].ends_with("Look. is done"));
}

#[test]
fn an_agent_that_fails_leaves_the_work_to_the_main_one() {
    let bench = Bench::new("agent-fails", &[]);
    let refused = r#"{"error":{"message":"Not today"}}"#;
    let model = FakeModel::start(vec![
        Reply::calls(&[], &[errand("explore", "Look")]),
        Reply::answer(&["It looks"]),
        Reply::answer(&["Then I look myself"]),
    ]);
    model.reply_to(&asked_to("Look"), Reply::status(400, refused));
    let outcome = play(&leading(&bench, &model), &bench.person).unwrap();
    assert_eq!(outcome.said, "Then I look myself");
    let report = &reports(&bench.person)[0];
    assert!(report.contains("couldn't do it") && report.contains("Not today"));
}

#[test]
fn a_stopped_agent_does_not_stop_the_others() {
    let bench = Bench::new("agent-stopped", &[]);
    let crew = &bench.person.crew;
    crew.stopped.lock().unwrap().push("Look here".into());
    let model = FakeModel::start(vec![
        Reply::calls(
            &[],
            &[
                errand("explore", "Look here"),
                errand("explore", "Look there"),
            ],
        ),
        Reply::answer(&["Seen"]),
        Reply::answer(&["Ok"]),
    ]);
    play(&leading(&bench, &model), &bench.person).unwrap();
    let results = results(&bench.person);
    assert!(results[0].1 && results[0].0.contains("The user stopped this agent"));
    assert_eq!(results[1], ("Seen".into(), false));
    assert_eq!(model.requests().len(), 3);
}
