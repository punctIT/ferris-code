use common::{Correspondent, PermissionMode, TeamTask, TeamTaskState};

use crate::subagent::{Crew as Members, OwnAgents};
use crate::turn::tests::conversation::user_messages::says;
use crate::turn::tests::project::changing::{Bench, write};
use crate::turn::tests::subagents::running::{
    Assistant, errand, leading, reports, results, tools_in,
};
use crate::turn::tests::*;

use TeamTaskState::{Done as Ended, Failed, Free, Waits};

fn share(input: Value) -> (&'static str, Value) {
    ("share_tasks", input)
}

fn told(task: &str) -> String {
    format!("and say why.]\\n{task}")
}

fn list(person: &Person) -> Vec<TeamTask> {
    let mut list = Vec::new();
    let hired = person.crew.hired.lock().unwrap();
    let mut seen = person.seen();
    for assistant in hired.iter() {
        seen.extend(assistant.seen.lock().unwrap().clone());
    }
    let changes = seen.into_iter().filter_map(|progress| match progress {
        Progress::Shared(change) => Some(change),
        _ => None,
    });
    let mut changes: Vec<_> = changes.collect();
    let how_far = |task: &TeamTask| task.state as usize;
    changes.sort_by_key(|change| change.tasks.iter().map(how_far).max());
    for change in changes {
        change.apply(&mut list);
    }
    list
}

fn states(person: &Person) -> Vec<TeamTaskState> {
    list(person).iter().map(|task| task.state).collect()
}

fn names(person: &Person) -> Vec<String> {
    let hired = person.crew.hired.lock().unwrap();
    hired.iter().map(|a| a.title().to_owned()).collect()
}

fn tasks_of(assistant: &Assistant) -> Vec<String> {
    let seen = assistant.seen.lock().unwrap().clone().into_iter();
    let tasks = seen.filter_map(|progress| match progress {
        Progress::Read(letter) if letter.from == Correspondent::Main => Some(letter.text),
        _ => None,
    });
    tasks.collect()
}

fn soon(reply: Reply) -> Reply {
    reply.slowly(Duration::from_millis(40))
}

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
