use common::{Effort, SessionSummary};

use crate::sessions::tests::project::changing::{Work, write};
use crate::sessions::tests::*;

const OTHER: &str = "atomic-chat/qwen-9";

fn choice(model: &str, mode: PermissionMode, thinking: bool) -> Choice {
    Choice {
        model: model.into(),
        mode,
        thinking,
        effort: None,
    }
}

fn choice_of(sessions: &[SessionSummary], id: SessionId) -> Option<Choice> {
    let known = sessions.iter().find(|session| session.id == id);
    known.unwrap().choice.clone()
}

#[test]
fn sessions_work_at_the_same_time_each_in_its_own_way() {
    let work = Work::new(
        "together",
        vec![write("first.txt", "1\n"), Reply::answer(&["First"])],
    );
    let elsewhere = FakeModel::start(vec![write("second.txt", "2\n"), Reply::answer(&["Second"])]);
    elsewhere.offer(&["qwen-9"]);
    work.connect_elsewhere(&elsewhere, true);
    let (first, app) = (work.session, &work.app);
    let second = app.new_project(work.folder.path().join("app"));
    app.messages(first);

    work.say(PermissionMode::AskBeforeEdits);
    let ask = app.wait_for_ask();
    let own = Choice {
        effort: Some(Effort::High),
        ..choice(OTHER, PermissionMode::AutoAcceptEdits, false)
    };
    app.ask(ClientRequest::SendPrompt {
        session: second,
        text: "Do it too".into(),
        pictures: Vec::new(),
        how: HowToAnswer {
            choice: own.clone(),
            agents: AgentModels::default(),
        },
    });
    work.is_now(second, Activity::Done);
    assert_eq!(work.text("second.txt").as_deref(), Some("2\n"));
    assert_eq!(work.text("first.txt"), None);
    assert_eq!(work.model.requests().len(), 1);

    app.ask(ClientRequest::Reply {
        session: first,
        ask: ask.id,
        reply: AskReply::AllowOnce,
    });
    work.is_now(first, Activity::Done);
    assert_eq!(work.text("first.txt").as_deref(), Some("1\n"));
    let asked = |model: &FakeModel, name: &str| {
        let requests = model.requests().into_iter();
        let bodies = requests.map(|asked| asked.body);
        bodies.filter(|body| body.contains(name)).count()
    };
    assert_eq!(
        (asked(&work.model, "fake-1"), asked(&elsewhere, "qwen-9")),
        (2, 2)
    );

    let Work { app, folder, .. } = work;
    app.quit();
    let app = App::start(folder.path().join("data"), &MemoryKeys::default());
    let known = &app.welcome.sessions;
    let usual = choice(MODEL, PermissionMode::AskBeforeEdits, true);
    assert_eq!(choice_of(known, first), Some(usual));
    assert_eq!(choice_of(known, second), Some(own));
    app.quit();
}

#[test]
fn a_choice_made_in_a_session_stays_in_it() {
    let folder = TestFolder::new("choice");
    let keys = MemoryKeys::default();
    let app = App::start(folder.path().into(), &keys);
    let (first, second) = (app.new_session(), app.new_session());
    let made = choice(OTHER, PermissionMode::Plan, false);
    app.ask(ClientRequest::Choose {
        session: first,
        choice: made.clone(),
    });
    let changed = app.wait_for(|event| match event {
        ServerEvent::SessionChanged(summary) => Some(summary),
        _ => None,
    });
    assert_eq!((changed.id, changed.choice), (first, Some(made.clone())));
    app.quit();

    let app = App::start(folder.path().into(), &keys);
    let known = &app.welcome.sessions;
    assert_eq!(choice_of(known, first), Some(made));
    assert_eq!(choice_of(known, second), None);
    app.quit();
}
