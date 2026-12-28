use crate::turn::tests::subagents::team_messages::*;

#[test]
fn agents_that_the_user_asks_for_are_started() {
    let bench = Bench::new("team-asked", &[]);
    let asked = "hai sa incercam , ponreste 2 subagetni care sa comunice intre ei";
    let whole = crate::context::user_message::whole(
        asked,
        &Skills::default(),
        Some(&crate::subagent::Crew::default()),
        8000,
        &bench.kit.permissions,
    );
    let script = json!({ "path": ".agents/agents/sender.md", "content": "Says hi\n" });
    let model = FakeModel::start(vec![
        Reply::calls(&[], &[("write_file", script.clone())]),
        Reply::calls(&[], &[("write_file", script)]),
        Reply::answer(&["The agents are ready"]),
        Reply::calls(&[], &[errand("general", WRITE)]),
        Reply::answer(&["Ok"]),
        Reply::answer(&["It wrote"]),
    ]);
    model.reply_to(&asked_to(WRITE), Reply::answer(&["Written"]));
    let mut task = leading(&bench, &model);
    task.history = vec![ChatMessage::user(whole.unwrap())];
    bench
        .kit
        .permissions
        .set_mode(common::PermissionMode::AutoAcceptEdits);
    play(&task, &bench.person).unwrap();
    let first = body(&model, 0);
    let first = first["messages"].to_string();
    assert!(first.contains(asked) && first.contains("start them now, also for a small test"));
    let after = |request: usize| messages(&model, request).pop().unwrap().to_string();
    assert!(after(1).contains("Start them first"), "{}", after(1));
    assert!(after(2).contains("It starts nothing"), "{}", after(2));
    assert!(after(3).contains("you started none"), "{}", after(3));
    assert_eq!(bench.person.crew.hired.lock().unwrap().len(), 1);
}

#[test]
fn the_user_can_speak_to_an_agent_at_work() {
    let bench = Bench::new("team-user", &[]);
    let model = FakeModel::start(vec![
        Reply::calls(&[], &[errand("general", WRITE)]),
        Reply::answer(&["It writes"]),
        Reply::answer(&["Ok"]),
    ]);
    let looks = Reply::calls(&["Reading"], &[read("sum.txt")]);
    model.reply_to(&asked_to(WRITE), soon(looks, 80));
    model.reply_to(&asked_to(WRITE), Reply::answer(&["Written in blue"]));
    let person = bench.person.clone();
    let speaker = std::thread::spawn(move || {
        while person.crew.hired.lock().unwrap().is_empty() {
            std::thread::sleep(Duration::from_millis(1));
        }
        std::thread::sleep(Duration::from_millis(30));
        let says = hired(&person, WRITE).says;
        says.lock().unwrap().push_back("Make it blue".into());
    });
    let task = leading(&bench, &model);
    play(&task, &bench.person).unwrap();
    speaker.join().unwrap();
    assert_eq!(asked_of(&model, WRITE).len(), 2);
    let last = messages(&model, asked_of(&model, WRITE)[1]);
    let words = last.last().unwrap()["content"].as_str().unwrap();
    assert!(words.contains("Nothing was stopped") && words.ends_with("\n\nMake it blue"));
    assert_eq!(task.tools.unwrap().turn(), 1);
}

#[test]
fn an_agent_that_is_done_goes_on_for_the_user_without_the_main_one() {
    let bench = Bench::new("team-assist", &[]);
    let model = FakeModel::start(vec![
        Reply::calls(&[], &[errand("general", WRITE)]),
        Reply::answer(&["It writes"]),
        Reply::answer(&["Ok"]),
    ]);
    model.reply_to(&asked_to(WRITE), Reply::answer(&["Written"]));
    model.reply_to(&asked_to(WRITE), Reply::answer(&["Now it is blue"]));
    let task = leading(&bench, &model);
    play(&task, &bench.person).unwrap();
    let before = model.requests().len();
    let writer = hired(&bench.person, WRITE);
    writer.says.lock().unwrap().push_back("Make it blue".into());
    bench.person.wants.lock().unwrap().push_back(WRITE.into());

    let provider = Provider::new().unwrap();
    let mut task = leading(&bench, &model);
    let tools = task.tools.take().unwrap();
    task.tools = Some(tools.leading(crate::subagent::Crew::default().after(vec![WRITE.into()])));
    let ended = runtime().block_on(assist(&provider, &task, FAST, &bench.person));
    assert_eq!(ended, Ok(Outcome::default()));
    assert_eq!(model.requests().len(), before + 1);
    let last = messages(&model, before);
    let words = last.last().unwrap()["content"].as_str().unwrap();
    assert!(words.contains("report only what is new") && words.ends_with("\n\nMake it blue"));
    let report = reports(&bench.person).pop().unwrap();
    assert!(report.ends_with("\"Write the sum\", after the user wrote to it]\nNow it is blue"));
}

#[test]
fn the_main_agent_goes_on_with_an_agent_from_before() {
    let bench = Bench::new("team-former", &[]);
    let model = FakeModel::start(vec![
        Reply::calls(&[], &[errand("general", WRITE)]),
        Reply::answer(&["It writes"]),
        Reply::answer(&["Ok"]),
        Reply::calls(&[], &[tell(WRITE, "Now in blue"), tell("nobody", "Hi")]),
        Reply::answer(&["It paints"]),
        Reply::answer(&["All blue"]),
    ]);
    model.reply_to(&asked_to(WRITE), Reply::answer(&["Written"]));
    model.reply_to(&asked_to(WRITE), Reply::answer(&["Blue"]));
    play(&leading(&bench, &model), &bench.person).unwrap();
    let mut task = leading(&bench, &model);
    let tools = task.tools.take().unwrap();
    task.tools = Some(tools.leading(crate::subagent::Crew::default().after(vec![WRITE.into()])));
    let outcome = play(&task, &bench.person).unwrap();
    assert_eq!(outcome.said, "All blue");
    let told = &results(&bench.person)[1..];
    assert!(told[0].0.contains("goes on with this now") && !told[0].1);
    assert!(told[1].0.contains("You can write to: Write the sum.") && told[1].1);
    let last = messages(&model, asked_of(&model, WRITE)[1]);
    let letter = last.last().unwrap()["content"].as_str().unwrap();
    assert!(letter.starts_with("[A message from the main agent, not from the user]\nNow in blue"));
    assert!(reports(&bench.person)[1].ends_with("[Report of \"Write the sum\"]\nBlue"));
}

#[test]
fn a_message_wakes_the_main_agent_that_only_waits() {
    let bench = Bench::new("team-main", &[]);
    let model = FakeModel::start(vec![
        Reply::calls(&[], &[errand("general", WRITE), errand("general", TEST)]),
        Reply::answer(&["Then skip it"]),
        Reply::answer(&["Ok"]),
    ]);
    model.reply_to(&asked_to(WRITE), soon(Reply::answer(&["Written"]), 200));
    let asks = tell("main", "There is no test folder");
    model.reply_to(&asked_to(TEST), Reply::calls(&[], &[asks]));
    model.reply_to(&asked_to(TEST), soon(Reply::answer(&["Tested"]), 100));
    let outcome = play(&leading(&bench, &model), &bench.person).unwrap();
    assert_eq!(outcome.said, "Ok");
    let seen = bench.person.seen();
    let read =
        |p: &&Progress| matches!(p, Progress::Read(letter) if letter.text.contains("test folder"));
    assert_eq!(seen.iter().filter(read).count(), 1);
}
