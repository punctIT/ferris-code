use common::PageSeen;

use crate::sessions::tests::*;

const PANEL: u64 = 1;
const TERMINAL: u64 = 2;

fn asked_to_look(folder: &TestFolder, model: &FakeModel) -> (App, SessionId) {
    let app = App::start(folder.path().join("data"), &MemoryKeys::default());
    app.connect(model);
    let session = app.new_project(folder.path().to_owned());
    app.inputs
        .send(Input::Joined(TERMINAL, mpsc::channel().0))
        .unwrap();
    app.say(session, "How does it look?");
    app.wait_for(|event| matches!(event, ServerEvent::PageWanted { .. }).then_some(()));
    (app, session)
}

fn answer(app: &App, from: u64, session: SessionId, page: Result<PageSeen, String>) {
    let seen = ClientRequest::PageSeen { session, page };
    app.inputs.send(Input::Asked(from, seen)).unwrap();
}

fn look() -> Reply {
    Reply::calls(&[], &[("see_page", serde_json::json!({}))])
}

#[test]
fn an_app_without_a_panel_does_not_speak_for_the_other() {
    let folder = TestFolder::new("service-page-two-apps");
    let model = FakeModel::start(vec![look(), Reply::answer(&["Nice"])]);
    let (app, session) = asked_to_look(&folder, &model);
    answer(&app, TERMINAL, session, Err("No panel here".into()));
    let page = PageSeen {
        address: "http://localhost:3000/".into(),
        text: "Total: 41 lei".into(),
        ..PageSeen::default()
    };
    answer(&app, PANEL, session, Ok(page));
    let ask = app.wait_for_ask();
    app.ask(ClientRequest::Reply {
        session,
        ask: ask.id,
        reply: AskReply::AllowOnce,
    });
    app.wait_until(Activity::Done);
    assert!(model.requests()[1].body.contains("Total: 41 lei"));
}

#[test]
fn the_model_hears_it_when_no_app_can_look() {
    let folder = TestFolder::new("service-page-nobody");
    let model = FakeModel::start(vec![look(), Reply::answer(&["Ok"])]);
    let (app, session) = asked_to_look(&folder, &model);
    answer(&app, PANEL, session, Err("Nothing is open".into()));
    app.inputs.send(Input::Left(TERMINAL)).unwrap();
    app.wait_until(Activity::Done);
    assert_eq!(model.requests().len(), 2);
}
