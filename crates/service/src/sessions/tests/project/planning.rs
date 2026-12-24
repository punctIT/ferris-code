use common::{AskAbout, SessionDetails, ToolKind, ToolOutput};
use serde_json::{Value, json};

use crate::sessions::tests::*;

const NOTES: &str = "## Next\n- Write the parser";

fn sent(model: &FakeModel, request: usize) -> Vec<Value> {
    let body: Value = serde_json::from_str(&model.requests()[request].body).unwrap();
    body["messages"].as_array().unwrap().clone()
}

fn last_block(messages: &[(Role, Vec<Block>)]) -> &Block {
    messages.last().unwrap().1.last().unwrap()
}

impl App {
    fn compact(&self, session: SessionId) {
        self.ask(ClientRequest::Compact {
            session,
            how: how(PermissionMode::default()),
        });
    }

    #[track_caller]
    fn problem(&self) -> String {
        self.wait_for(|event| match event {
            ServerEvent::Error { message, .. } => Some(message),
            _ => None,
        })
    }

    #[track_caller]
    pub(in crate::sessions::tests) fn details(&self, session: SessionId) -> SessionDetails {
        self.ask(ClientRequest::OpenSession(session));
        self.wait_for(|event| match event {
            ServerEvent::SessionOpened { details, .. } => Some(details),
            _ => None,
        })
    }
}

#[test]
fn a_plan_waits_for_a_yes_and_stays_in_the_talk() {
    let folder = TestFolder::new("hub-plan");
    folder.write("app/a.txt", "one\n");
    let plan = "# Write b\n\n1. Add `b.txt`";
    let model = FakeModel::start(vec![
        Reply::calls(&[], &[("propose_plan", json!({ "plan": plan }))]),
        Reply::calls(
            &[],
            &[("write_file", json!({ "path": "b.txt", "content": "b" }))],
        ),
        Reply::answer(&["Done"]),
    ]);
    let keys = MemoryKeys::default();
    let app = App::start(folder.path().join("data"), &keys);
    app.connect(&model);
    let session = app.new_project(folder.path().join("app"));
    app.ask(ClientRequest::SendPrompt {
        session,
        text: "Plan it".into(),
        pictures: Vec::new(),
        how: how(PermissionMode::Plan),
    });
    let ask = app.wait_for_ask();
    assert_eq!(ask.about, AskAbout::Plan);
    app.ask(ClientRequest::Choose {
        session,
        choice: how(PermissionMode::AutoAcceptEdits).choice,
    });
    app.ask(ClientRequest::Choose {
        session,
        choice: how(PermissionMode::Plan).choice,
    });
    assert_eq!(tools(&app.messages(session))[0].1, ToolStatus::Waiting);
    app.ask(ClientRequest::Reply {
        session,
        ask: ask.id,
        reply: AskReply::AllowInSession,
    });
    app.wait_until(Activity::Done);
    app.quit();
    let written = std::fs::read_to_string(folder.path().join("app/b.txt"));
    assert_eq!(written.unwrap(), "b");

    let app = App::start(folder.path().join("data"), &keys);
    let choice = app.welcome.sessions[0].choice.as_ref().unwrap();
    assert_eq!(choice.mode, PermissionMode::AutoAcceptEdits);
    let messages = app.messages(session);
    let Block::Tool(shown) = &messages[1].1[0] else {
        panic!("the plan is a block");
    };
    assert_eq!(
        (shown.kind, shown.status),
        (ToolKind::Plan, ToolStatus::Passed)
    );
    assert_eq!(shown.output, ToolOutput::Markdown(plan.into()));
    app.quit();
}

#[test]
fn a_summary_takes_the_place_of_what_was_said_even_after_a_restart() {
    let folder = TestFolder::new("hub-compact");
    let keys = MemoryKeys::default();
    let model = FakeModel::start(vec![
        Reply::answer(&["Hello, Ana"]),
        Reply::answer(&[NOTES]),
        Reply::answer(&["Yes"]),
    ]);
    let app = App::start(folder.path().into(), &keys);
    app.connect(&model);
    let session = app.new_session();
    app.compact(session);
    assert!(app.problem().contains("nothing to summarize"));
    app.say(session, "I am Ana");
    app.wait_until(Activity::Done);
    app.compact(session);
    app.wait_until(Activity::Thinking);
    app.wait_until(Activity::Idle);
    app.compact(session);
    assert!(app.problem().contains("nothing to summarize"));
    app.retry(session);
    app.quit();

    let app = App::start(folder.path().into(), &keys);
    app.connect(&model);
    let messages = app.messages(session);
    assert_eq!(messages.len(), 3);
    assert_eq!(messages[1], assistant("Hello, Ana"));
    let Block::Tool(shown) = last_block(&messages) else {
        panic!("the summary is a block");
    };
    assert_eq!(shown.output, ToolOutput::Markdown(NOTES.into()));
    let used = app.details(session).context_used;
    assert!(used > 0.0 && used < 0.06, "{used}");

    app.say(session, "Go on?");
    app.wait_until(Activity::Done);
    app.quit();
    assert!(sent(&model, 1)[1].to_string().contains("I am Ana"));
    let last = sent(&model, 2);
    assert_eq!(last.len(), 3);
    assert!(last[1]["content"].as_str().unwrap().contains(NOTES));
    assert_eq!(last[2]["content"], "Go on?");
}

#[test]
fn a_failed_summary_changes_nothing() {
    let folder = TestFolder::new("hub-compact-fails");
    let model = FakeModel::start(vec![
        Reply::answer(&["Hello, Ana"]),
        Reply::status(404, r#"{"error":{"message":"No such model"}}"#),
        Reply::answer(&["Yes"]),
    ]);
    let app = App::start(folder.path().into(), &MemoryKeys::default());
    app.connect(&model);
    let session = app.new_session();
    app.say(session, "I am Ana");
    app.wait_until(Activity::Done);
    app.compact(session);
    app.wait_until(Activity::Idle);
    let messages = app.messages(session);
    let Block::Notice(why) = last_block(&messages) else {
        panic!("it says why");
    };
    assert!(why.text.contains("No such model") && why.remedy.is_none());
    app.say(session, "Who am I?");
    app.wait_until(Activity::Done);
    let texts: Vec<Value> = sent(&model, 2)[1..]
        .iter()
        .map(|m| m["content"].clone())
        .collect();
    assert_eq!(texts, ["I am Ana", "Hello, Ana", "Who am I?"]);
    app.quit();
}
