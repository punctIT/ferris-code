use std::fs;

use agent::project::commands::lock_is_possible;
use common::{Concern, MessageId, Process, ProcessStatus, SessionDetails};
use serde_json::{Value, json};

use crate::sessions::tests::*;

pub(in crate::sessions::tests) fn write(path: &str, content: &str) -> Reply {
    Reply::calls(
        &[],
        &[("write_file", json!({ "path": path, "content": content }))],
    )
}

fn run(input: Value) -> Reply {
    Reply::calls(&[], &[("run_command", input)])
}

pub(in crate::sessions::tests) struct Work {
    pub(in crate::sessions::tests) folder: TestFolder,
    keys: MemoryKeys,
    pub(in crate::sessions::tests) model: FakeModel,
    pub(in crate::sessions::tests) app: App,
    pub(in crate::sessions::tests) session: SessionId,
}

impl Work {
    pub(in crate::sessions::tests) fn new(name: &str, replies: Vec<Reply>) -> Self {
        let folder = TestFolder::new(name);
        folder.write("app/a.txt", "one\n");
        let model = FakeModel::start(replies);
        let keys = MemoryKeys::default();
        let app = App::start(folder.path().join("data"), &keys);
        app.connect(&model);
        let session = app.new_project(folder.path().join("app"));
        Self {
            folder,
            keys,
            model,
            app,
            session,
        }
    }

    pub(in crate::sessions::tests) fn start_again(self) -> Self {
        self.app.quit();
        let app = App::start(self.folder.path().join("data"), &self.keys);
        app.connect(&self.model);
        Self { app, ..self }
    }

    pub(in crate::sessions::tests) fn say(&self, mode: PermissionMode) {
        self.app.ask(ClientRequest::SendPrompt {
            session: self.session,
            text: "Do it".into(),
            pictures: Vec::new(),
            how: how(mode),
        });
    }

    pub(in crate::sessions::tests) fn reply(&self, reply: AskReply) -> Concern {
        let ask = self.app.wait_for_ask();
        let common::AskAbout::Permission(permission) = &ask.about else {
            panic!("it is not a question");
        };
        self.app.ask(ClientRequest::Reply {
            session: self.session,
            ask: ask.id,
            reply,
        });
        permission.concern
    }

    pub(in crate::sessions::tests) fn details(&self) -> SessionDetails {
        self.app.ask(ClientRequest::OpenSession(self.session));
        self.app.wait_for(|event| match event {
            ServerEvent::SessionOpened { details, .. } => Some(details),
            _ => None,
        })
    }

    pub(in crate::sessions::tests) fn undo(&self, message: MessageId) {
        self.app.ask(ClientRequest::UndoChanges {
            session: self.session,
            message,
        });
        self.app.wait_for(|event| match event {
            ServerEvent::DetailsChanged { .. } => Some(()),
            _ => None,
        });
    }

    pub(in crate::sessions::tests) fn text(&self, name: &str) -> Option<String> {
        fs::read_to_string(self.folder.path().join("app").join(name)).ok()
    }

    fn last_request(&self) -> Value {
        serde_json::from_str(&self.model.requests().last().unwrap().body).unwrap()
    }
}

#[test]
fn changes_are_counted_and_undone_even_after_a_restart() {
    let work = Work::new(
        "hub-undo",
        vec![
            Reply::calls(&[], &[("read_file", json!({ "path": "a.txt" }))]),
            write("a.txt", "two\n"),
            write("new/b.txt", "b\n"),
            Reply::answer(&["Done"]),
            Reply::answer(&["I see"]),
        ],
    );
    work.say(PermissionMode::AskBeforeEdits);
    assert_eq!(work.reply(AskReply::AllowOnce), Concern::ChangesFiles);
    let counted = work.app.wait_for(|event| match event {
        ServerEvent::DetailsChanged { details, .. } => {
            (!details.changes.is_empty()).then_some(details.changes)
        }
        _ => None,
    });
    assert_eq!((counted[0].added, counted[0].removed), (1, 1));
    work.reply(AskReply::AllowOnce);
    work.app.wait_until(Activity::Done);

    let work = work.start_again();
    let details = work.details();
    let paths: Vec<&str> = details.changes.iter().map(|c| c.path.as_str()).collect();
    assert_eq!(paths, ["a.txt", "new/b.txt"]);
    let [changed] = details.changed_by[..] else {
        panic!("one message changed files");
    };
    assert_eq!((changed.message, changed.files), (MessageId(1), 2));
    work.undo(changed.message);
    assert_eq!(work.text("a.txt").as_deref(), Some("one\n"));
    assert_eq!(work.text("new/b.txt"), None);
    assert!(work.details().changed_by.is_empty());
    let messages = work.app.messages(work.session);
    assert!(notice(&messages).starts_with("2 files are back"));

    work.say(PermissionMode::AskBeforeEdits);
    work.app.wait_until(Activity::Done);
    let sent = work.last_request()["messages"].to_string();
    assert!(sent.contains("The user undid your changes"));
    work.app.ask(ClientRequest::DeleteSession(work.session));
    work.app
        .wait_for(|event| matches!(event, ServerEvent::SessionDeleted(_)).then_some(()));
    let changes = work.folder.path().join("data/changes");
    assert_eq!(fs::read_dir(changes).unwrap().count(), 0);
    work.app.quit();
}

#[test]
fn a_command_is_always_allowed_after_a_restart_too() {
    let hello = || run(json!({ "command": "echo hello" }));
    let done = || Reply::answer(&["Done"]);
    let work = Work::new("hub-always", vec![hello(), done(), hello(), done()]);
    work.say(PermissionMode::AutoAcceptEdits);
    let asked = if lock_is_possible() {
        Concern::RunsLocked
    } else {
        Concern::RunsCommand
    };
    assert_eq!(work.reply(AskReply::AllowAlways), asked);
    work.app.wait_until(Activity::Done);
    let kept = work.text(".ferris/allowed.toml").unwrap();
    assert!(kept.contains("echo hello"));
    let work = work.start_again();
    work.say(PermissionMode::AutoAcceptEdits);
    work.app.wait_until(Activity::Done);
    let passed = ("echo hello".to_owned(), ToolStatus::Passed);
    let ran = tools(&work.app.messages(work.session));
    assert_eq!(ran, [passed.clone(), passed]);
    work.app.quit();
}

#[test]
fn accepting_edits_answers_the_one_that_waits() {
    let work = Work::new(
        "hub-mode",
        vec![
            write("b.txt", "b"),
            write("c.txt", "c"),
            Reply::answer(&["Done"]),
        ],
    );
    work.say(PermissionMode::AskBeforeEdits);
    work.app.wait_for_ask();
    work.app.ask(ClientRequest::Choose {
        session: work.session,
        choice: how(PermissionMode::AutoAcceptEdits).choice,
    });
    work.app.wait_until(Activity::Done);
    assert_eq!(work.text("b.txt").as_deref(), Some("b"));
    assert_eq!(work.text("c.txt").as_deref(), Some("c"));
    work.app.quit();
}

#[test]
fn turning_full_auto_on_answers_what_was_waiting() {
    let work = Work::new(
        "hub-full-auto",
        vec![
            run(json!({ "command": "echo ready" })),
            write("b.txt", "b"),
            Reply::answer(&["Done"]),
        ],
    );
    work.say(PermissionMode::AskBeforeEdits);
    work.app.wait_for_ask();
    work.app.ask(ClientRequest::Choose {
        session: work.session,
        choice: how(PermissionMode::FullAuto).choice,
    });
    work.app.wait_until(Activity::Done);
    assert_eq!(work.text("b.txt").as_deref(), Some("b"));
    work.app.quit();
}

#[test]
fn a_command_in_the_background_is_followed_and_stopped() {
    let work = Work::new(
        "hub-background",
        vec![
            run(json!({ "command": "echo ready; sleep 60", "background": true })),
            Reply::answer(&["It runs"]),
        ],
    );
    let process = |app: &App, wanted: fn(&Process) -> bool| {
        app.wait_for(|event| match event {
            ServerEvent::ProcessUpdated { process, .. } => wanted(&process).then_some(process),
            _ => None,
        })
    };
    work.say(PermissionMode::AskBeforeEdits);
    work.reply(AskReply::AllowOnce);
    let (mut writes, mut done) = (None, false);
    let running = work.app.wait_for(|event| {
        match event {
            ServerEvent::ProcessUpdated { process, .. } if !process.output.is_empty() => {
                writes = Some(process);
            }
            ServerEvent::ActivityChanged { activity, .. } => done |= activity == Activity::Done,
            _ => {}
        }
        writes.take_if(|_| done)
    });
    assert!(running.status.is_running());
    assert_eq!(running.output, ["ready"]);
    assert_eq!(work.details().processes.len(), 1);
    work.app.ask(ClientRequest::StopProcess {
        session: work.session,
        process: running.id,
    });
    process(&work.app, |p| p.status == ProcessStatus::Stopped);
    work.app.quit();
}
