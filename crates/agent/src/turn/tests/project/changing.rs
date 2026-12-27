use common::{Permission, PermissionMode, ToolOutput};

use crate::project::commands::Reach;
use crate::turn::tests::*;
use crate::web::Engine;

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
    bench
        .kit
        .permissions
        .always_allow(command_text, Reach::Everything);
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
