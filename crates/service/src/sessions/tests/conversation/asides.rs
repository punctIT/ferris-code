use std::thread::sleep;

use agent::fake::Asked;
use common::SessionSummary;
use serde_json::{Value, json};

use crate::sessions::tests::project::changing::Work;
use crate::sessions::tests::subagents::running::slowly;
use crate::sessions::tests::*;

const BESIDE: &str = "in a side chat";

impl Work {
    fn ask_aside(&self, text: &str) -> SessionId {
        self.app.ask(ClientRequest::StartAside {
            session: self.session,
            title: "On the side".into(),
            text: text.into(),
            how: how(PermissionMode::AskBeforeEdits),
        });
        self.app.wait_for(|event| match event {
            ServerEvent::AsideStarted { session, aside } => {
                (session == self.session).then_some(aside)
            }
            _ => None,
        })
    }

    fn until_asked(&self, times: usize) {
        while self.model.requests().len() < times {
            sleep(Duration::from_millis(5));
        }
    }

    fn known(&self, id: SessionId) -> Option<SessionSummary> {
        self.app.ask(ClientRequest::OpenSession(id));
        self.app.wait_for(|event| match event {
            ServerEvent::SessionOpened { summary, .. } => Some(Some(summary)),
            ServerEvent::Error { .. } => Some(None),
            _ => None,
        })
    }
}

fn read_a() -> Reply {
    Reply::calls(&[], &[("read_file", json!({ "path": "a.txt" }))])
}

fn body(asked: &Asked) -> Value {
    serde_json::from_str(&asked.body).unwrap()
}

fn beside(work: &Work) -> Vec<Asked> {
    let mut all = work.model.requests();
    all.retain(|asked| asked.body.contains(BESIDE));
    all
}

fn whole() -> String {
    "word ".repeat(400)
}

#[test]
fn a_side_chat_knows_the_work_and_leaves_no_trace_in_it() {
    let work = Work::new("aside-talk", vec![read_a(), slowly()]);
    work.model.reply_to(BESIDE, Reply::answer(&["It says one"]));
    work.say(PermissionMode::AskBeforeEdits);
    work.until_asked(2);
    let aside = work.ask_aside("What is in it?");
    work.is_now(aside, Activity::Idle);
    let talk = [user("What is in it?"), assistant("It says one")];
    assert_eq!(work.app.messages(aside), talk);
    let summary = work.known(aside).unwrap();
    assert!(summary.aside && summary.parent == Some(work.session));
    assert_eq!(summary.title, "On the side");

    let requests = work.model.requests();
    let (lead, asked) = (body(&requests[1]), body(&beside(&work)[0]));
    assert_eq!(asked["tools"], lead["tools"]);
    let (known, sent) = (lead["messages"].as_array(), asked["messages"].as_array());
    let (known, sent) = (known.unwrap(), sent.unwrap());
    assert_eq!(sent[..known.len()], known[..]);
    assert_eq!(sent.len(), known.len() + 1);
    let last = sent.last().unwrap()["content"].as_str().unwrap();
    assert!(last.ends_with("\n\nWhat is in it?"));

    work.is_now(work.session, Activity::Done);
    let messages = work.app.messages(work.session);
    assert_eq!(messages[1].1.last(), Some(&Block::Text(whole())));
    work.model.reply(Reply::answer(&["Later"]));
    work.app.say(work.session, "Go on");
    work.is_now(work.session, Activity::Done);
    let lead = work.model.requests().last().unwrap().body.clone();
    assert!(!lead.contains("What is in it?") && !lead.contains("It says one"));

    let work = work.start_again();
    work.model.reply_to(BESIDE, Reply::answer(&["Because"]));
    work.app.say(aside, "Why?");
    work.is_now(aside, Activity::Idle);
    let asked = body(beside(&work).last().unwrap());
    let sent = asked["messages"].as_array().unwrap();
    let [.., later, before, answer, question] = &sent[..] else {
        panic!("a talk");
    };
    assert_eq!(later["content"], "Later");
    assert_eq!(before["content"], "What is in it?");
    assert_eq!(answer["content"], "It says one");
    let question = question["content"].as_str().unwrap();
    assert!(question.contains(BESIDE) && question.ends_with("\n\nWhy?"));
    assert_eq!(work.app.messages(aside).len(), 4);
    assert_eq!(work.app.messages(work.session).len(), 4);

    assert_eq!(work.files(), 2);
    work.app.ask(ClientRequest::DeleteSession(work.session));
    work.app
        .wait_for(|event| (event == ServerEvent::SessionDeleted(work.session)).then_some(()));
    assert_eq!(work.files(), 0);
    work.app.quit();
}

#[test]
fn a_side_chat_only_looks() {
    let work = Work::new("aside-looks", vec![Reply::answer(&["Hello"])]);
    work.say(PermissionMode::AskBeforeEdits);
    work.is_now(work.session, Activity::Done);
    let change = json!({ "path": "a.txt", "content": "two\n" });
    let helper = json!({ "kind": "general", "title": "T", "task": "Change it" });
    let tries = [("write_file", change), ("spawn_agent", helper)];
    for reply in [
        Reply::calls(&[], &tries),
        read_a(),
        Reply::answer(&["It says one"]),
    ] {
        work.model.reply_to(BESIDE, reply);
    }
    let aside = work.ask_aside("Make it two");
    work.is_now(aside, Activity::Idle);
    let last = &beside(&work)[2].body;
    assert_eq!(
        last.matches("In this side chat you can only look").count(),
        2
    );
    assert!(work.app.messages(aside)[1].1.len() == 2);
    let folder = work.folder.path().join("app");
    assert_eq!(
        std::fs::read_to_string(folder.join("a.txt")).unwrap(),
        "one\n"
    );
    assert_eq!(work.files(), 2);
    work.app.quit();
}

#[test]
fn a_side_chat_and_the_work_stop_and_go_alone() {
    let work = Work::new("aside-alone", vec![slowly()]);
    work.model.reply_to(BESIDE, slowly());
    work.model.reply_to(BESIDE, slowly());
    work.say(PermissionMode::AskBeforeEdits);
    work.until_asked(1);
    let first = work.ask_aside("First");
    let second = work.ask_aside("Second");
    work.until_asked(3);
    work.app.ask(ClientRequest::Interrupt(first));
    work.is_now(first, Activity::Idle);
    work.app.ask(ClientRequest::DeleteSession(first));
    work.app
        .wait_for(|event| (event == ServerEvent::SessionDeleted(first)).then_some(()));
    work.app.ask(ClientRequest::Interrupt(work.session));
    work.is_now(work.session, Activity::Idle);
    work.is_now(second, Activity::Idle);
    let messages = work.app.messages(second);
    assert_eq!(messages, [user("Second"), assistant(&whole())]);
    assert!(work.known(first).is_none());
    work.app.quit();
}

#[test]
fn a_side_chat_can_begin_empty_and_next_to_a_plain_chat() {
    let folder = TestFolder::new("aside-chat");
    let model = FakeModel::start(vec![Reply::answer(&["Blue"])]);
    let app = App::start(folder.path().join("data"), &MemoryKeys::default());
    app.connect(&model);
    let session = app.new_session();
    app.say(session, "Which color?");
    app.wait_until(Activity::Done);
    app.ask(ClientRequest::StartAside {
        session,
        title: "Side chat".into(),
        text: String::new(),
        how: how(PermissionMode::AskBeforeEdits),
    });
    let aside = app.wait_for(|event| match event {
        ServerEvent::AsideStarted { aside, .. } => Some(aside),
        _ => None,
    });
    assert_eq!(app.messages(aside), []);
    model.reply_to(BESIDE, Reply::answer(&["The sea"]));
    app.say(aside, "Why?");
    app.wait_for(|event| match event {
        ServerEvent::ActivityChanged {
            session,
            activity: Activity::Idle,
        } => (session == aside).then_some(()),
        _ => None,
    });
    assert_eq!(app.messages(aside), [user("Why?"), assistant("The sea")]);
    assert_eq!(app.messages(session).len(), 2);
    let sent = body(&model.requests()[1])["messages"].clone();
    assert_eq!(sent[2]["content"], "Blue");
    app.quit();
}
