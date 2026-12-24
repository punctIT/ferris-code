use common::{WaitingId, WaitingMessage};

use crate::sessions::tests::*;

const SLOW: Duration = Duration::from_millis(60);

struct Talk {
    folder: TestFolder,
    model: FakeModel,
    app: App,
    session: SessionId,
}

impl Talk {
    fn start(name: &str, replies: Vec<Reply>) -> Self {
        let folder = TestFolder::new(name);
        folder.write("project/notes.txt", "Buy milk\n");
        let model = FakeModel::start(replies);
        let app = App::start(folder.path().join("data"), &MemoryKeys::default());
        app.connect(&model);
        let session = app.new_project(folder.path().join("project"));
        Self {
            folder,
            model,
            app,
            session,
        }
    }

    #[track_caller]
    fn line(&self) -> Vec<WaitingMessage> {
        self.app.wait_for(|event| match event {
            ServerEvent::WaitingChanged { waiting, .. } => Some(waiting),
            _ => None,
        })
    }

    #[track_caller]
    fn say_meanwhile(&self, text: &str) -> WaitingId {
        self.app.say(self.session, text);
        let line = self.line();
        let last = line.last().expect("it waits");
        assert_eq!(last.text, text);
        last.id
    }

    fn sent(&self, request: usize) -> Vec<(String, String)> {
        let body: serde_json::Value =
            serde_json::from_str(&self.model.requests()[request].body).unwrap();
        let messages = body["messages"].as_array().unwrap().iter().skip(1);
        let text = |value: &serde_json::Value| value.as_str().unwrap_or_default().to_owned();
        messages
            .map(|m| (text(&m["role"]), text(&m["content"])))
            .collect()
    }
}

fn long() -> Reply {
    Reply::answer(&["word "; 200]).slowly(Duration::from_millis(20))
}

#[test]
fn a_message_sent_meanwhile_is_read_at_the_next_step() {
    let talk = Talk::start(
        "waiting-step",
        vec![
            Reply::calls(
                &["Let ", "me ", "look."],
                &[("read_file", serde_json::json!({ "path": "notes.txt" }))],
            )
            .slowly(SLOW),
            Reply::answer(&["Milk, in French: lait"]),
        ],
    );
    talk.app.say(talk.session, "What do I buy?");
    talk.app.wait_until(Activity::Working);
    talk.say_meanwhile("Say it in French");
    assert!(talk.line().is_empty());
    talk.app.wait_until(Activity::Done);
    let messages = talk.app.messages(talk.session);
    let roles: Vec<Role> = messages.iter().map(|(role, _)| *role).collect();
    let both = [Role::User, Role::Assistant];
    assert_eq!(roles, [both, both].concat());
    assert_eq!(messages[2], user("Say it in French"));
    assert_eq!(messages[3], assistant("Milk, in French: lait"));
    assert_eq!(
        tools(&messages),
        [("notes.txt".to_owned(), ToolStatus::Passed)]
    );
    let sent = talk.sent(1);
    let roles: Vec<&str> = sent.iter().map(|(role, _)| role.as_str()).collect();
    assert_eq!(roles, ["user", "assistant", "tool", "user"]);
    assert!(sent[3].1.contains("while you were working") && sent[3].1.ends_with("in French"));

    talk.app.quit();
    let app = App::start(talk.folder.path().join("data"), &MemoryKeys::default());
    assert_eq!(app.messages(talk.session), messages);
    app.quit();
}

#[test]
fn what_still_waits_at_the_end_is_answered_next() {
    let first = Reply::answer(&["The ", "first ", "answer"]).slowly(SLOW);
    let talk = Talk::start("waiting-end", vec![first, Reply::answer(&["Both read"])]);
    talk.app.say(talk.session, "One");
    talk.app.wait_until(Activity::Working);
    talk.say_meanwhile("Two");
    talk.say_meanwhile("Three");
    talk.app.wait_until(Activity::Done);
    let expected = [
        user("One"),
        assistant("The first answer"),
        user("Two"),
        user("Three"),
        assistant("Both read"),
    ];
    assert_eq!(talk.app.messages(talk.session), expected);
    let texts: Vec<String> = talk.sent(1).into_iter().map(|(_, text)| text).collect();
    assert!(texts[0].starts_with("One\n\n[Today is "));
    assert_eq!(texts[1..3], ["The first answer", "Two"]);
    assert!(texts[3].ends_with("Three"));
    talk.app.quit();
}

#[test]
fn send_now_adds_to_what_is_going_on() {
    let first = Reply::answer(&["word "; 40]).slowly(Duration::from_millis(15));
    let talk = Talk::start("waiting-now", vec![first, Reply::answer(&["Right away"])]);
    talk.app.say(talk.session, "Tell me everything");
    talk.app.wait_until(Activity::Working);
    let later = talk.say_meanwhile("Later");
    talk.say_meanwhile("Then this");
    let message = talk.say_meanwhile("Be brief");
    let session = talk.session;
    talk.app.ask(ClientRequest::DropWaiting {
        session,
        message: later,
    });
    assert_eq!(talk.line().len(), 2);
    talk.app
        .ask(ClientRequest::SendWaiting { session, message });
    let line = talk.line();
    let line: Vec<_> = line.iter().map(|w| (w.text.as_str(), w.now)).collect();
    assert_eq!(line, [("Be brief", true), ("Then this", false)]);
    talk.app.wait_until(Activity::Done);
    let messages = talk.app.messages(session);
    let whole = "word ".repeat(40);
    let expected = [
        user("Tell me everything"),
        assistant(&whole),
        user("Be brief"),
        user("Then this"),
        assistant("Right away"),
    ];
    assert_eq!(messages, expected);
    assert_eq!(talk.model.requests().len(), 2);
    talk.app.quit();
}

#[test]
fn stopping_keeps_what_waits() {
    let talk = Talk::start("waiting-stop", vec![long(), Reply::answer(&["Here"])]);
    talk.app.say(talk.session, "Tell me everything");
    talk.app.wait_until(Activity::Working);
    let message = talk.say_meanwhile("Be brief");
    let session = talk.session;
    talk.app
        .ask(ClientRequest::SendWaiting { session, message });
    assert!(talk.line()[0].now);
    talk.app.ask(ClientRequest::Interrupt(session));
    assert!(!talk.line()[0].now);
    talk.app.wait_until(Activity::Idle);
    talk.app.ask(ClientRequest::OpenSession(session));
    let waiting = talk.app.wait_for(|event| match event {
        ServerEvent::SessionOpened { waiting, .. } => Some(waiting),
        _ => None,
    });
    assert_eq!(waiting.len(), 1);
    talk.app
        .ask(ClientRequest::SendWaiting { session, message });
    talk.app.wait_until(Activity::Done);
    let messages = talk.app.messages(session);
    assert_eq!(messages[2..], [user("Be brief"), assistant("Here")]);
    talk.app.quit();
}
