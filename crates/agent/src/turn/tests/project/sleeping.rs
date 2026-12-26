use tokio::select;
use tokio::time::{Instant, sleep};

use crate::project::commands::Commands;
use crate::turn::tests::conversation::user_messages::says;
use crate::turn::tests::project::changing::{Bench, command};
use crate::turn::tests::*;

const BUILD: &str = "echo begun; sleep 3; echo built";
const LONG_BUILD: &str = "echo begun; sleep 60; echo built";

fn build(text: &str) -> (&'static str, Value) {
    let input = json!({ "command": text, "background": "work", "seconds": 1 });
    ("run_command", input)
}

fn sleeps(person: &Person) -> usize {
    let seen = person.seen().into_iter();
    seen.filter(|p| matches!(p, Progress::Asleep)).count()
}

fn last_message(model: &FakeModel, request: usize) -> String {
    let body = body(model, request);
    let last = body["messages"].as_array().unwrap().last().unwrap().clone();
    last["content"].as_str().unwrap().to_owned()
}

#[test]
fn the_agent_sleeps_until_its_build_ends() {
    let bench = Bench::new("sleeping-build", &[AskReply::AllowOnce]);
    let model = FakeModel::start(vec![
        Reply::calls(&[], &[build(BUILD)]),
        Reply::answer(&["It builds."]),
        Reply::answer(&["Built."]),
    ]);
    let outcome = play(&bench.task(&model), &bench.person).unwrap();
    assert_eq!((outcome.said.as_str(), outcome.halt), ("Built.", None));
    assert_eq!((model.requests().len(), sleeps(&bench.person)), (3, 1));
    let started = last_message(&model, 1);
    assert!(started.contains("as process 1") && started.contains("You are woken"));
    let woken = last_message(&model, 2);
    assert!(woken.contains("Process 1 ended after"), "{woken}");
    assert!(woken.contains("Exit code 0") && woken.contains("\nbuilt"));
}

#[test]
fn what_takes_long_is_not_stopped_but_slept_through() {
    let mut bench = Bench::new("sleeping-long", &[AskReply::AllowOnce]);
    bench.kit.commands = Arc::new(Commands::patient_for(Duration::from_secs(1)));
    let model = FakeModel::start(vec![
        Reply::calls(&[], &[command("echo begun; sleep 3; echo bad; exit 3")]),
        Reply::answer(&["It takes a while."]),
        Reply::answer(&["It failed."]),
    ]);
    let outcome = play(&bench.task(&model), &bench.person).unwrap();
    assert_eq!(outcome.said, "It failed.");
    assert!(last_message(&model, 1).contains("goes on in the background as process 1"));
    let woken = last_message(&model, 2);
    assert!(
        woken.contains("Exit code 3") && woken.contains("bad"),
        "{woken}"
    );
}

#[test]
fn the_user_wakes_it_too() {
    let bench = Bench::new("sleeping-user", &[AskReply::AllowOnce]);
    says(&bench.person, 2, 5, "Stop the build");
    let stop = json!({ "process": 1, "stop": true });
    let model = FakeModel::start(vec![
        Reply::calls(&[], &[build(LONG_BUILD)]),
        Reply::answer(&["It builds."]),
        Reply::calls(&[], &[("check_command", stop)]),
        Reply::answer(&["Stopped."]),
    ]);
    let started = Instant::now();
    let outcome = play(&bench.task(&model), &bench.person).unwrap();
    assert!(started.elapsed() < Duration::from_secs(30));
    assert_eq!(
        (outcome.said.as_str(), model.requests().len()),
        ("Stopped.", 4)
    );
}

#[test]
fn a_build_that_outlives_a_stopped_answer_is_told_with_the_next() {
    let bench = Bench::new("sleeping-stopped", &[AskReply::AllowOnce]);
    let model = FakeModel::start(vec![
        Reply::calls(&[], &[build(BUILD)]),
        Reply::answer(&["It builds."]),
        Reply::answer(&["Here."]),
        Reply::answer(&["Built."]),
    ]);
    let (provider, task) = (Provider::new().unwrap(), bench.task(&model));
    let outcome = runtime().block_on(async {
        let asleep = async {
            while sleeps(&bench.person) == 0 {
                sleep(Duration::from_millis(20)).await;
            }
        };
        select! {
            _ = run(&provider, &task, FAST, &bench.person) => panic!("it slept"),
            () = asleep => {}
        }
        run(&provider, &task, FAST, &bench.person).await.unwrap()
    });
    assert_eq!(
        (outcome.said.as_str(), model.requests().len()),
        ("Built.", 4)
    );
    assert!(last_message(&model, 3).contains("Process 1 ended after"));
}

#[test]
fn looking_again_and_again_becomes_a_sleep() {
    let bench = Bench::new("sleeping-looks", &[AskReply::AllowOnce]);
    let look = || Reply::calls(&[], &[("check_command", json!({ "process": 1 }))]);
    let text = "echo begun; sleep 1; echo more; sleep 3; echo built";
    let model = FakeModel::start(vec![
        Reply::calls(&[], &[build(text)]),
        look(),
        look(),
        Reply::answer(&["Built."]),
    ]);
    let outcome = play(&bench.task(&model), &bench.person).unwrap();
    assert_eq!(
        (outcome.said.as_str(), model.requests().len()),
        ("Built.", 4)
    );
    assert!(last_message(&model, 2).contains("Don't look again"));
    let looked = last_message(&model, 3);
    assert!(
        looked.starts_with("Exit code 0") && looked.contains("built"),
        "{looked}"
    );
}

#[test]
fn a_server_never_keeps_it_from_ending() {
    let bench = Bench::new("sleeping-server", &[AskReply::AllowOnce]);
    let server = json!({ "command": "echo up; sleep 60", "background": "server", "seconds": 1 });
    let model = FakeModel::start(vec![
        Reply::calls(&[], &[("run_command", server)]),
        Reply::answer(&["It runs."]),
    ]);
    let outcome = play(&bench.task(&model), &bench.person).unwrap();
    assert_eq!(
        (outcome.said.as_str(), sleeps(&bench.person)),
        ("It runs.", 0)
    );
}
