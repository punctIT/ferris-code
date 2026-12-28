use crate::turn::tests::subagents::shared_tasks::*;

#[test]
fn agents_take_the_tasks_of_a_list_by_themselves() {
    let bench = Bench::new("share-list", &[]);
    let tasks = json!({ "agents": 2, "about": "It is a shop", "tasks": [
        { "task": "Page" }, "Style", { "task": "Check", "after": [1, 2] },
    ]});
    let model = FakeModel::start(vec![
        Reply::calls(&[], &[share(tasks)]),
        Reply::answer(&["The shop is ready"]),
    ]);
    model.reply_to(&told("Page"), soon(Reply::answer(&["Made page.html"])));
    model.reply_to(&told("Style"), soon(Reply::answer(&["Made style.css"])));
    model.reply_to(&told("Check"), Reply::answer(&["Both work"]));
    let outcome = play(&leading(&bench, &model), &bench.person).unwrap();
    assert_eq!((&*outcome.said, outcome.halt), ("The shop is ready", None));
    assert_eq!(names(&bench.person), ["Agent 1", "Agent 2"]);
    assert_eq!(model.requests().len(), 5);

    let [(news, false)] = &results(&bench.person)[..] else {
        panic!("one result");
    };
    assert!(news.contains(": Page]\nMade page.html") && news.contains(": Check]\nBoth work"));
    assert!(reports(&bench.person).is_empty());
    let check = model
        .requests()
        .into_iter()
        .find(|r| r.body.contains(&told("Check")));
    let check = check.unwrap().body;
    assert!(check.contains("[Task 3 of 3, yours alone.") && check.contains("It is a shop"));
    assert!(check.contains("Made page.html") && check.contains("Made style.css"));

    let list = list(&bench.person);
    assert_eq!(states(&bench.person), [Ended; 3]);
    assert_eq!(list[2].result.as_deref(), Some("Both work"));
    let hired = bench.person.crew.hired.lock().unwrap();
    let mut taken: Vec<String> = hired.iter().flat_map(tasks_of).collect();
    taken.sort();
    assert_eq!(taken, ["Check", "Page", "Style"]);
}

#[test]
fn a_task_can_be_for_one_agent_only() {
    let bench = Bench::new("share-named", &[]);
    let tasks = json!({ "agents": 2, "tasks": [
        { "task": "Page" }, { "task": "Check", "after": 1, "agent": "@QA" },
    ]});
    let model = FakeModel::start(vec![
        Reply::calls(&[], &[share(tasks)]),
        Reply::answer(&["Ok"]),
    ]);
    model.reply_to(&told("Page"), Reply::answer(&["Made"]));
    model.reply_to(&told("Check"), Reply::answer(&["Fine"]));
    play(&leading(&bench, &model), &bench.person).unwrap();
    assert_eq!(names(&bench.person), ["QA", "Agent 1"]);
    let list = list(&bench.person);
    assert_eq!(list[1].who.as_deref(), Some("QA"));
    assert_eq!(states(&bench.person), [Ended; 2]);
}

#[test]
fn what_an_agent_drops_is_taken_by_another() {
    let bench = Bench::new("share-dropped", &[]);
    let tasks = json!({ "agents": 2, "tasks": ["Page", "Style"] });
    let model = FakeModel::start(vec![
        Reply::calls(&[], &[share(tasks)]),
        Reply::answer(&["Ok"]),
    ]);
    let refusal = r#"{"error":{"message":"Not today"}}"#;
    model.reply_to(&told("Page"), Reply::status(400, refusal));
    model.reply_to(&told("Style"), soon(Reply::answer(&["Made style.css"])));
    model.reply_to(&told("Page"), Reply::answer(&["Made page.html"]));
    play(&leading(&bench, &model), &bench.person).unwrap();
    assert_eq!(states(&bench.person), [Ended; 2]);
    let list = list(&bench.person);
    assert_eq!(list[0].who, list[1].who);
    assert!(results(&bench.person)[0].0.contains("Made page.html"));
}

#[test]
fn a_task_is_not_done_before_the_answer_it_waits_for() {
    let bench = Bench::new("share-question", &[]);
    let tasks = json!({ "agents": 2, "tasks": ["Page", "Style"] });
    let model = FakeModel::start(vec![
        Reply::calls(&[], &[share(tasks)]),
        Reply::answer(&["Ok"]),
    ]);
    let asks = |to: &str| json!({ "to": to, "text": "Which color?", "needs_answer": true });
    let asked = Reply::calls(&[], &[("tell_agent", asks("Agent 2"))]);
    model.reply_to(&told("Page"), asked);
    model.reply_to(&told("Page"), Reply::answer(&["I wait for the color"]));
    model.reply_to(&told("Page"), Reply::answer(&["Made it blue"]));
    model.reply_to(
        &told("Style"),
        Reply::calls(&[], &[read("sum.txt")]).slowly(Duration::from_millis(60)),
    );
    model.reply_to(&told("Style"), Reply::answer(&["Blue"]));
    play(&leading(&bench, &model), &bench.person).unwrap();
    let list = list(&bench.person);
    assert_eq!(list[0].result.as_deref(), Some("Made it blue"));
    assert_eq!(states(&bench.person), [Ended; 2]);
}

#[test]
fn an_agent_ends_its_own_work_before_it_takes_from_the_list() {
    let bench = Bench::new("share-later", &[]);
    let tasks = json!({ "tasks": [{ "task": "Check", "agent": "Look" }] });
    let model = FakeModel::start(vec![
        Reply::calls(&[], &[errand("general", "Look"), share(tasks)]),
        Reply::answer(&["They work"]),
        Reply::answer(&["Ok"]),
    ]);
    let looks = r#""content":"Look""#;
    model.reply_to(looks, soon(Reply::answer(&["Seen"])));
    model.reply_to(&told("Check"), Reply::answer(&["Fine"]));
    play(&leading(&bench, &model), &bench.person).unwrap();
    assert_eq!(names(&bench.person), ["Look"]);
    assert_eq!(states(&bench.person), [Ended]);
    let reports = reports(&bench.person).concat();
    assert!(reports.contains("[Report of \"Look\"]\nSeen") && reports.contains(": Check]\nFine"));
}

#[test]
fn a_task_for_someone_who_is_gone_is_for_everyone() {
    let bench = Bench::new("share-gone", &[]);
    let tasks = json!({ "agents": 2, "tasks": [
        "Page", { "task": "Check", "agent": "QA" }, { "task": "Ship", "after": [2] },
    ]});
    let model = FakeModel::start(vec![
        Reply::calls(&[], &[share(tasks)]),
        Reply::answer(&["Ok"]),
    ]);
    let refusal = r#"{"error":{"message":"Not today"}}"#;
    model.reply_to(&told("Page"), soon(Reply::answer(&["Made page.html"])));
    model.reply_to(&told("Check"), Reply::status(400, refusal));
    model.reply_to(&told("Check"), Reply::answer(&["Fine"]));
    model.reply_to(&told("Ship"), Reply::answer(&["Sent"]));
    play(&leading(&bench, &model), &bench.person).unwrap();
    assert_eq!(names(&bench.person), ["QA", "Agent 1"]);
    assert_eq!(states(&bench.person), [Ended; 3]);
    let who = list(&bench.person).into_iter().map(|task| task.who);
    assert!(who.flatten().all(|who| who == "Agent 1"));
}
