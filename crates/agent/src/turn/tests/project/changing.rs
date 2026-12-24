use common::{Permission, PermissionMode, ToolOutput};
use tokio::time::{Instant, sleep};

use crate::turn::tests::*;
use crate::web::Engine;

const LONG_TIME: Duration = Duration::from_secs(30);

pub(in crate::turn::tests) struct Bench {
    pub(in crate::turn::tests) folder: TestFolder,
    pub(in crate::turn::tests) kit: Kit,
    pub(in crate::turn::tests) engine: Option<Engine>,
    pub(in crate::turn::tests) person: Person,
}

impl Bench {
    pub(in crate::turn::tests) fn new(name: &str, replies: &[AskReply]) -> Self {
        let folder = TestFolder::new(name);
        folder.write("app/sum.txt", "2 + 2 = 5\n");
        folder.write("other/notes.txt", "outside\n");
        Self {
            folder,
            kit: Kit::default(),
            engine: None,
            person: Person::who_says(replies),
        }
    }

    pub(in crate::turn::tests) fn task(&self, model: &FakeModel) -> Task {
        let mut task = task(
            Api::ChatCompletions,
            model,
            vec![ChatMessage::user("Fix it")],
        );
        let boundary = Boundary::new(&self.folder.path().join("app")).unwrap();
        let toolbox = Toolbox::new(boundary, Arc::default(), self.kit.clone(), 1);
        task.tools = Some(toolbox.searching_with(self.engine.clone()));
        task
    }

    pub(in crate::turn::tests) fn work(&self, calls: &[(&str, Value)]) -> Vec<(String, bool)> {
        let mut replies: Vec<Reply> = calls
            .iter()
            .map(|call| Reply::calls(&[], std::slice::from_ref(call)))
            .collect();
        replies.push(Reply::answer(&["Done"]));
        let model = FakeModel::start(replies);
        play(&self.task(&model), &self.person).unwrap();
        let said = self.person.seen().into_iter();
        let results = said.filter_map(|progress| match progress {
            Progress::Said(ChatMessage::Tool {
                content, failed, ..
            }) => Some((content, failed)),
            _ => None,
        });
        results.collect()
    }

    pub(in crate::turn::tests) fn asked(&self) -> Vec<Permission> {
        let asked = self.person.asked.lock().unwrap();
        let permissions = asked.iter().map(|about| match about {
            AskAbout::Permission(permission) => permission.clone(),
            other => panic!("not a permission: {other:?}"),
        });
        permissions.collect()
    }

    pub(in crate::turn::tests) fn text(&self, name: &str) -> Option<String> {
        std::fs::read_to_string(self.folder.path().join(name)).ok()
    }
}

pub(in crate::turn::tests) fn edit(path: &str, old: &str, new: &str) -> (&'static str, Value) {
    let input = json!({ "path": path, "old_text": old, "new_text": new });
    ("edit_file", input)
}

pub(in crate::turn::tests) fn write(path: &str, content: &str) -> (&'static str, Value) {
    ("write_file", json!({ "path": path, "content": content }))
}

pub(super) fn command(command: &str) -> (&'static str, Value) {
    ("run_command", json!({ "command": command }))
}

#[test]
fn a_change_is_shown_before_it_is_made() {
    let no = AskReply::Deny { why: None };
    let bench = Bench::new("changing-asks", &[no, AskReply::AllowOnce]);
    let results = bench.work(&[
        read("sum.txt"),
        edit("sum.txt", "5", "3"),
        edit("sum.txt", "5", "4"),
    ]);
    assert!(results[1].1 && results[1].0.contains("didn't allow"));
    assert!(!results[2].1);
    assert_eq!(bench.text("app/sum.txt").as_deref(), Some("2 + 2 = 4\n"));
    let asked = bench.asked();
    assert_eq!(asked[0].concern, Concern::ChangesFiles);
    let ToolOutput::Diff(diff) = &asked[1].preview else {
        panic!("not a diff");
    };
    assert_eq!(diff.lines[1].text, "2 + 2 = 4");
    let statuses: Vec<ToolStatus> = bench.person.tools().iter().map(|t| t.2).collect();
    use ToolStatus::{Denied, Passed};
    assert_eq!(statuses, [Passed, Denied, Passed]);
}

#[test]
fn a_yes_for_the_session_accepts_every_edit_inside() {
    let bench = Bench::new(
        "changing-session",
        &[AskReply::AllowInSession, AskReply::AllowInSession],
    );
    bench.work(&[
        write("a.txt", "a"),
        write("b.txt", "b"),
        write("../other/c.txt", "c"),
        write("../other/c.txt", "d"),
        write(".git/config", "e"),
    ]);
    let concerns: Vec<Concern> = bench.asked().iter().map(|p| p.concern).collect();
    assert_eq!(concerns, [Concern::ChangesFiles, Concern::OutsideFolder]);
    let mode = bench.kit.permissions.mode();
    assert_eq!(mode, PermissionMode::AutoAcceptEdits);
    assert_eq!(bench.text("app/b.txt").as_deref(), Some("b"));
    assert_eq!(bench.text("other/c.txt").as_deref(), Some("d"));
    assert_eq!(bench.text("app/.git/config"), None);
}

#[test]
fn plan_mode_writes_nothing_and_runs_nothing() {
    let bench = Bench::new("changing-plan", &[]);
    bench.kit.permissions.set_mode(PermissionMode::Plan);
    let command_text = "echo x > made.txt";
    bench.kit.permissions.always_allow(command_text, false);
    let results = bench.work(&[
        read("sum.txt"),
        edit("sum.txt", "5", "4"),
        write("new.txt", "x"),
        command("echo x > made.txt"),
    ]);
    let refused = |i: usize| results[i].1 && results[i].0.contains("plan mode");
    assert!(refused(1) && refused(2) && refused(3));
    assert_eq!(bench.text("app/sum.txt").as_deref(), Some("2 + 2 = 5\n"));
    let app = bench.folder.path().join("app");
    assert_eq!(std::fs::read_dir(app).unwrap().count(), 1);
    assert!(bench.asked().is_empty());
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
    let beat = if cfg!(windows) {
        "while ($true) { Add-Content beat.txt x; Start-Sleep -Milliseconds 20 }"
    } else {
        "while true; do echo x >> beat.txt; sleep 0.02; done"
    };
    let model = FakeModel::start(vec![Reply::calls(&[], &[command(beat)])]);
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
fn a_local_model_that_writes_its_call_as_text_still_changes_the_file() {
    let bench = Bench::new("change-written", &[AskReply::AllowOnce]);
    let (name, input) = write("hello.txt", "Merry Christmas\n");
    let call = json!({ "name": name, "arguments": input });
    let answer = format!("Here it is:\n\n```json\n{call:#}\n```\nThe file is ready.");
    let pieces: Vec<&str> = answer.split_inclusive(' ').collect();
    let model = FakeModel::start(vec![
        Reply::answer(&pieces),
        Reply::answer(&["Created `hello.txt`."]),
    ]);
    play(&bench.task(&model), &bench.person).unwrap();
    let written = std::fs::read_to_string(bench.folder.path().join("app/hello.txt"));
    assert_eq!(written.unwrap(), "Merry Christmas\n");
    let heard = bench.person.heard();
    assert_eq!(heard.replace('\n', ""), "Here it is:Created `hello.txt`.");

    let messages = &body(&model, 1)["messages"];
    let made = &messages[1]["tool_calls"][0];
    assert_eq!(made["function"]["name"], "write_file");
    assert_eq!(messages[2]["tool_call_id"], made["id"]);
    assert_eq!(messages[2]["role"], "tool");
}

#[test]
fn an_answer_that_only_starts_like_a_call_is_heard_whole() {
    let bench = Bench::new("change-not-written", &[]);
    let answer = "{\"name\": \"read";
    let model = FakeModel::start(vec![Reply::answer(&["{\"na", "me\": \"read"])]);
    play(&bench.task(&model), &bench.person).unwrap();
    assert_eq!(bench.person.heard(), answer);
}

#[cfg(windows)]
#[test]
fn a_locked_command_asks_again_before_it_gets_out() {
    let bench = Bench::new(
        "changing-locked",
        &[AskReply::AllowAlways, AskReply::AllowOnce],
    );
    bench.kit.permissions.set_lock(true);
    let text = "Set-Content ../other/new.txt mine";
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
fn in_full_auto_nothing_waits_for_the_user() {
    let bench = Bench::new("turn-full-auto", &[]);
    bench.kit.permissions.set_mode(PermissionMode::FullAuto);
    let question = json!({ "question": "Tabs or spaces?", "options": ["Tabs", "Spaces"] });
    let done = bench.work(&[
        (
            "write_file",
            json!({ "path": "new.txt", "content": "new\n" }),
        ),
        ("read_file", json!({ "path": "../other/notes.txt" })),
        ("run_command", json!({ "command": "echo ready" })),
        ("ask_user", question),
    ]);
    let failed: Vec<bool> = done.iter().map(|(_, failed)| *failed).collect();
    assert_eq!(failed, [false, false, false, true], "{done:?}");
    assert!(done[3].0.contains("Decide yourself"));
    assert!(bench.asked().is_empty());
    let task = bench.task(&FakeModel::start(Vec::new()));
    let tools = task.tools.unwrap().specs();
    assert!(!tools.iter().any(|tool| tool.name == "ask_user"));
}
