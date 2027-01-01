use crate::turn::tests::subagents::team_messages::*;

#[test]
fn the_one_who_finds_a_mistake_sends_it_to_the_one_who_made_it() {
    let bench = Bench::new("team-repairs", &[]);
    let model = FakeModel::start(vec![
        Reply::calls(&[], &[errand("general", WRITE), errand("general", TEST)]),
        Reply::answer(&["Both are happy"]),
    ]);
    model.reply_to(&asked_to(WRITE), Reply::answer(&["Written"]));
    model.reply_to(&asked_to(WRITE), Reply::answer(&["Repaired"]));
    let wrong = tell(WRITE, "sum.txt:1 says 5");
    model.reply_to(&asked_to(TEST), soon(Reply::calls(&[], &[wrong]), 80));
    model.reply_to(&asked_to(TEST), Reply::answer(&["It was wrong"]));
    let outcome = play(&leading(&bench, &model), &bench.person).unwrap();
    assert_eq!(outcome.said, "Both are happy");
    assert_eq!(model.requests().len(), 6);

    let results = results(&bench.person);
    assert_eq!(
        results,
        [("Written".into(), false), ("It was wrong".into(), false)]
    );
    let [report] = &reports(&bench.person)[..] else {
        panic!("one report");
    };
    assert!(report.ends_with("[Report of \"Write the sum\"]\nRepaired"));

    let [first, again] = asked_of(&model, WRITE)[..] else {
        panic!("the writer is asked twice");
    };
    let (first, again) = (messages(&model, first), messages(&model, again));
    assert_eq!(first[..], again[..first.len()]);
    assert_eq!(again[first.len()]["content"], "Written");
    let letter = again.last().unwrap()["content"].as_str().unwrap();
    assert!(letter.starts_with("[A message from the agent \"Test the sum\", not from the user]"));
    assert!(letter.contains("\nsum.txt:1 says 5\n") && letter.contains("only what is new"));
    let read = Letter {
        from: Correspondent::Agent(TEST.into()),
        to: Correspondent::Agent(WRITE.into()),
        text: "sum.txt:1 says 5".into(),
    };
    assert_eq!(read_by(&hired(&bench.person, WRITE)), [read]);
    assert_eq!(*bench.person.crew.back.lock().unwrap(), [WRITE]);
}

#[test]
fn a_message_to_someone_at_work_costs_no_request() {
    let bench = Bench::new("team-meanwhile", &[]);
    let model = FakeModel::start(vec![
        Reply::calls(&[], &[errand("general", WRITE), errand("general", TEST)]),
        Reply::answer(&["Ok"]),
    ]);
    let looks = Reply::calls(&["Reading"], &[read("sum.txt")]);
    model.reply_to(&asked_to(WRITE), soon(looks, 80));
    model.reply_to(&asked_to(WRITE), Reply::answer(&["Written with tabs"]));
    let tabs = tell("write the sum", "The tests want tabs");
    model.reply_to(&asked_to(TEST), Reply::calls(&[], &[tabs]));
    model.reply_to(&asked_to(TEST), Reply::answer(&["Tested"]));
    play(&leading(&bench, &model), &bench.person).unwrap();
    assert_eq!(model.requests().len(), 6);
    assert!(bench.person.crew.back.lock().unwrap().is_empty());
    let last = messages(&model, asked_of(&model, WRITE)[1]);
    let letter = last.last().unwrap()["content"].as_str().unwrap();
    assert!(letter.ends_with("not from the user]\nThe tests want tabs"));
    let team = "[Beside you in the team: \\\"Write the sum\\\". Write to them with tell_agent, never through a file. What they write comes to you by itself.]";
    let first = asked_of(&model, TEST)[0];
    assert!(model.requests()[first].body.contains(team));
}

#[test]
fn agents_that_start_one_after_the_other_still_talk() {
    let bench = Bench::new("team-one-by-one", &[]);
    let model = FakeModel::start(vec![
        Reply::calls(&[], &[errand("general", WRITE)]),
        soon(
            Reply::calls(&["And", " now"], &[errand("general", TEST)]),
            60,
        ),
        Reply::answer(&["Both are at work"]),
        Reply::answer(&["They talked"]),
    ]);
    let asks = json!({ "to": "test-the sum", "text": "Say blue", "needs_answer": true });
    model.reply_to(&asked_to(WRITE), Reply::calls(&[], &[("tell_agent", asks)]));
    model.reply_to(&asked_to(WRITE), Reply::answer(&["I wait"]));
    model.reply_to(&asked_to(WRITE), Reply::answer(&["It said blue"]));
    model.reply_to(&asked_to(TEST), Reply::answer(&["Blue"]));
    let outcome = play(&leading(&bench, &model), &bench.person).unwrap();
    assert_eq!(outcome.said, "They talked");
    let letter = |from: &str, to: &str, text: &str| Letter {
        from: Correspondent::Agent(from.into()),
        to: Correspondent::Agent(to.into()),
        text: text.into(),
    };
    let asked = letter(WRITE, TEST, "Say blue");
    assert_eq!(read_by(&hired(&bench.person, TEST)), [asked]);
    let answer = letter(TEST, WRITE, "Blue");
    assert_eq!(read_by(&hired(&bench.person, WRITE)), [answer]);
    assert!(reports(&bench.person).concat().contains("It said blue"));
}

#[test]
fn a_message_for_nobody_reaches_someone() {
    let bench = Bench::new("team-nobody", &[]);
    let model = FakeModel::start(vec![
        Reply::calls(&[], &[errand("general", WRITE)]),
        Reply::answer(&["It writes"]),
        Reply::answer(&["I read it"]),
        Reply::answer(&["I read it"]),
    ]);
    let lost = tell("Receiver", "Say blue");
    model.reply_to(&asked_to(WRITE), Reply::calls(&[], &[lost]));
    model.reply_to(&asked_to(WRITE), Reply::answer(&["Sent"]));
    play(&leading(&bench, &model), &bench.person).unwrap();
    let read = |p: &&Progress| matches!(p, Progress::Read(letter) if letter.text == "For \"Receiver\", who isn't there: Say blue");
    assert_eq!(bench.person.seen().iter().filter(read).count(), 1);

    let model = FakeModel::start(vec![
        Reply::calls(&[], &[errand("general", WRITE), errand("general", TEST)]),
        Reply::answer(&["Ok"]),
        Reply::answer(&["Ok"]),
    ]);
    let person = Person::default();
    let lost = tell("Receiver", "Say blue");
    model.reply_to(&asked_to(WRITE), Reply::calls(&[], &[lost]));
    model.reply_to(&asked_to(WRITE), Reply::answer(&["Sent"]));
    model.reply_to(&asked_to(TEST), Reply::answer(&["I wait"]));
    model.reply_to(&asked_to(TEST), Reply::answer(&["Blue"]));
    play(&leading(&bench, &model), &person).unwrap();
    let read = read_by(&hired(&person, TEST));
    assert!(read.len() == 1 && read[0].text == "Say blue");
}

#[test]
fn every_agent_has_the_tool_to_write() {
    let bench = Bench::new("team-tools", &[]);
    let model = FakeModel::start(vec![
        Reply::calls(&[], &[errand("explore", "One"), errand("explore", "Two")]),
        Reply::calls(&[], &[errand("general", WRITE)]),
        Reply::answer(&["It writes"]),
        Reply::answer(&["Ok"]),
    ]);
    for task in ["One", "Two", WRITE] {
        slowly(&model, task, 5);
    }
    play(&leading(&bench, &model), &bench.person).unwrap();
    let has_it = |model: &FakeModel, task: &str| {
        tools_in(model, asked_of(model, task)[0]).contains(&"tell_agent".into())
    };
    assert!(["One", "Two"].iter().all(|task| has_it(&model, task)));
    assert!(has_it(&model, WRITE));
    let alone = messages(&model, asked_of(&model, WRITE)[0]);
    assert_eq!(alone.len(), 2);

    let model = FakeModel::start(vec![
        Reply::calls(&[], &[errand("explore", LOOK), errand("general", WRITE)]),
        Reply::answer(&["Ok"]),
    ]);
    slowly(&model, LOOK, 5);
    slowly(&model, WRITE, 5);
    play(&leading(&bench, &model), &bench.person).unwrap();
    assert!([LOOK, WRITE].iter().all(|task| has_it(&model, task)));
}

#[test]
fn a_question_is_answered_by_the_words_an_agent_ends_with() {
    let bench = Bench::new("team-question", &[]);
    let model = FakeModel::start(vec![
        Reply::calls(&[], &[errand("explore", LOOK), errand("general", WRITE)]),
        Reply::answer(&["Ok"]),
    ]);
    let asks = json!({ "to": WRITE, "text": "Which file?", "needs_answer": true });
    model.reply_to(&asked_to(LOOK), Reply::calls(&[], &[("tell_agent", asks)]));
    model.reply_to(&asked_to(LOOK), Reply::answer(&["I wait"]));
    model.reply_to(&asked_to(LOOK), Reply::answer(&["It is in sum.txt"]));
    let looks = Reply::calls(&["Reading"], &[read("sum.txt")]);
    model.reply_to(&asked_to(WRITE), soon(looks, 80));
    model.reply_to(&asked_to(WRITE), Reply::answer(&["sum.txt has it"]));
    play(&leading(&bench, &model), &bench.person).unwrap();
    let last = messages(&model, asked_of(&model, WRITE)[1]);
    let letter = last.last().unwrap()["content"].as_str().unwrap();
    assert!(letter.contains("Which file?") && letter.contains("An answer is awaited"));
    let answer = Letter {
        from: Correspondent::Agent(WRITE.into()),
        to: Correspondent::Agent(LOOK.into()),
        text: "sum.txt has it".into(),
    };
    assert_eq!(read_by(&hired(&bench.person, LOOK)), [answer]);
    assert_eq!(asked_of(&model, LOOK).len(), 3);
}
