use common::Correspondent;

use crate::turn::tests::extensions::helping::{
    Assistant, asked_of, asked_to, errand, leading, reports, results, slowly, tools_in,
};
use crate::turn::tests::project::changing::Bench;
use crate::turn::tests::*;

const WRITE: &str = "Write the sum";
const TEST: &str = "Test the sum";
const LOOK: &str = "Find the sum";

fn tell(to: &str, text: &str) -> (&'static str, Value) {
    ("tell_agent", json!({ "to": to, "text": text }))
}

fn soon(reply: Reply, pause: u64) -> Reply {
    reply.slowly(Duration::from_millis(pause))
}

fn messages(model: &FakeModel, request: usize) -> Vec<Value> {
    let body = body(model, request);
    body["messages"].as_array().unwrap().clone()
}

fn hired(person: &Person, title: &str) -> Assistant {
    let hired = person.crew.hired.lock().unwrap();
    hired.iter().find(|a| a.title() == title).unwrap().clone()
}

fn read_by(assistant: &Assistant) -> Vec<Letter> {
    let seen = assistant.seen.lock().unwrap().clone().into_iter();
    let read = seen.filter_map(|progress| match progress {
        Progress::Read(letter) => Some(letter),
        _ => None,
    });
    read.collect()
}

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
    let team = "[Beside you in the team: \\\"Write the sum\\\". tell_agent writes to them.]";
    let first = asked_of(&model, TEST)[0];
    assert!(model.requests()[first].body.contains(team));
}

#[test]
fn only_a_team_gets_the_tool_to_write() {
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
    assert!(["One", "Two"].iter().all(|task| !has_it(&model, task)));
    assert!(!has_it(&model, WRITE));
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
