use tokio::time::{Instant, sleep};

use crate::project::commands::lock_is_possible;
use crate::project::commands::tests::words::{BEAT, KEPT_OUT, WRITE_OUTSIDE};
use crate::turn::tests::project::changing::{Bench, command};
use crate::turn::tests::*;

const LONG_TIME: Duration = Duration::from_secs(30);

fn left_running(text: &str) -> (&'static str, Value) {
    (
        "run_command",
        json!({ "command": text, "background": true, "seconds": 20 }),
    )
}

fn look_at(process: u32) -> (&'static str, Value) {
    ("check_command", json!({ "process": process }))
}

#[test]
fn a_command_runs_after_a_yes_and_then_always() {
    let bench = Bench::new("changing-command", &[AskReply::AllowAlways]);
    let results = bench.work(&[
        command("echo hello"),
        read("sum.txt"),
        command("echo hello"),
    ]);
    assert_eq!(results[0], ("Exit code 0\nhello".into(), false));
    assert_eq!(results[2], results[0]);
    let asked = bench.asked();
    assert_eq!(asked.len(), 1);
    assert_eq!(asked[0].concern, Concern::RunsCommand);
    assert_eq!(asked[0].target, "echo hello");
}

#[test]
fn a_failing_or_endless_command_is_reported() {
    let bench = Bench::new(
        "changing-fails",
        &[AskReply::AllowOnce, AskReply::AllowOnce],
    );
    let endless = json!({ "command": "echo begun; sleep 60", "seconds": 1 });
    let results = bench.work(&[command("exit 3"), ("run_command", endless)]);
    assert_eq!(results[0], ("Exit code 3\n[It wrote nothing]".into(), true));
    assert!(results[1].1 && results[1].0.contains("didn't end in 1 seconds"));
    let notes: Vec<Option<String>> = bench
        .person
        .seen()
        .into_iter()
        .filter_map(|progress| match progress {
            Progress::ToolChanged(call) if call.status == ToolStatus::Failed => Some(call.note),
            _ => None,
        })
        .collect();
    let expected = ["exit code 3", "Stopped after 1 s"].map(|note| Some(note.to_owned()));
    assert_eq!(notes, expected);
}

#[test]
fn a_command_in_the_background_can_be_checked_and_stopped() {
    let bench = Bench::new("changing-background", &[AskReply::AllowOnce]);
    let server = json!({ "command": "echo ready; sleep 60", "background": true });
    let check = |stop: bool| ("check_command", json!({ "process": 1, "stop": stop }));
    let results = bench.work(&[
        ("run_command", server),
        check(false),
        check(true),
        ("check_command", json!({ "process": 7 })),
    ]);
    assert!(results[0].0.contains("as process 1"));
    assert!(results[1].0.starts_with("It is still running"));
    assert!(results[2].0.starts_with("It was stopped"));
    assert!(results[3].1);
}

#[test]
fn stopping_the_answer_stops_its_command() {
    let bench = Bench::new("changing-interrupted", &[AskReply::AllowOnce]);
    let model = FakeModel::start(vec![Reply::calls(&[], &[command(BEAT)])]);
    let task = bench.task(&model);
    let provider = Provider::new().unwrap();
    runtime().block_on(async {
        let run = run(&provider, &task, FAST, &bench.person);
        let mut run = Box::pin(run);
        let end = Instant::now() + LONG_TIME;
        while bench.text("app/beat.txt").is_none() {
            assert!(Instant::now() < end, "it never started");
            tokio::select! {
                _ = &mut run => panic!("it ended"),
                () = sleep(Duration::from_millis(5)) => {}
            }
        }
    });
    let size = || bench.text("app/beat.txt").map(|text| text.len());
    let end = std::time::Instant::now() + LONG_TIME;
    loop {
        let before = size();
        std::thread::sleep(Duration::from_millis(300));
        if size() == before {
            break;
        }
        assert!(std::time::Instant::now() < end, "it goes on");
    }
}

#[test]
fn a_locked_command_asks_again_before_it_gets_out() {
    if !lock_is_possible() {
        return;
    }
    let bench = Bench::new(
        "changing-locked",
        &[AskReply::AllowAlways, AskReply::AllowOnce],
    );
    bench.kit.permissions.set_lock(true);
    let text = WRITE_OUTSIDE;
    let free = json!({ "command": text, "outside": true });
    let results = bench.work(&[command(text), command(text), ("run_command", free)]);
    assert!(results[0].1 && results[0].0.contains("run it again with outside"));
    assert!(results[1].1 && !results[2].1);
    let asked = bench.asked();
    let concerns: Vec<Concern> = asked.iter().map(|asked| asked.concern).collect();
    assert_eq!(concerns, [Concern::RunsLocked, Concern::RunsCommand]);
    assert!(bench.text("other/new.txt").is_some());
}

#[test]
fn a_command_runs_in_the_folder_it_was_given() {
    let yes = [AskReply::AllowOnce, AskReply::AllowOnce];
    let bench = Bench::new("commands-folder", &yes);
    bench
        .folder
        .write("app/it's a [web] page/here.txt", "found\n");
    let there = "it's a [web] page";
    let show = "cat here.txt";
    let results = bench.work(&[
        ("run_command", json!({ "command": show, "folder": there })),
        ("run_command", json!({ "command": show, "path": there })),
        ("run_command", json!({ "command": show, "folder": "gone" })),
    ]);
    assert_eq!(results[0], ("Exit code 0\nfound".into(), false));
    assert_eq!(results[1], results[0]);
    assert!(results[2].1 && results[2].0.contains("There is no folder gone"));
    let asked = bench.asked();
    assert_eq!(asked.len(), 2);
    assert!(asked[0].target.starts_with("cd ") && asked[0].target.ends_with(show));
}

#[test]
fn a_server_is_left_alone_as_soon_as_it_names_its_address() {
    let bench = Bench::new("commands-server", &[AskReply::AllowOnce]);
    let started = Instant::now();
    let server = "echo starting; sleep 1; echo 'Local: http://localhost:5173/'; sleep 60";
    let results = bench.work(&[left_running(server)]);
    assert!(started.elapsed() < Duration::from_secs(15));
    assert!(results[0].0.contains("as process 1") && results[0].0.contains(":5173"));
}

#[test]
fn a_look_tells_only_what_is_new() {
    let bench = Bench::new("commands-news", &[AskReply::AllowOnce]);
    let server = "echo 'http://localhost:1/'; sleep 2; echo second; sleep 60";
    let again = json!({ "process": 1, "all": true });
    let results = bench.work(&[left_running(server), look_at(1), ("check_command", again)]);
    assert!(results[0].0.contains("localhost:1/") && !results[0].0.contains("second"));
    assert!(results[1].0.contains("new since") && results[1].0.ends_with("\nsecond"));
    assert!(!results[1].0.contains("localhost"));
    assert!(results[2].0.contains("localhost:1/\nsecond"));
}

#[test]
fn what_the_lock_stops_in_the_background_is_explained_too() {
    if !lock_is_possible() {
        return;
    }
    let bench = Bench::new("commands-kept-out", &[AskReply::AllowOnce]);
    bench.kit.permissions.set_lock(true);
    let results = bench.work(&[left_running(KEPT_OUT)]);
    let told = &results[0].0;
    assert!(told.contains("run it again with outside"), "{told}");
}
