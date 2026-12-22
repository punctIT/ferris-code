use super::*;

#[test]
fn a_session_can_be_renamed_pinned_and_deleted() {
    let folder = TestFolder::new("hub-manage");
    let keys = MemoryKeys::default();
    let app = App::start(folder.path().into(), &keys);
    let first = app.new_session();
    let second = app.new_session();
    app.ask(ClientRequest::RenameSession {
        session: first,
        title: "  A better\n name ".into(),
    });
    app.ask(ClientRequest::PinSession {
        session: first,
        pinned: true,
    });
    let changed = app.wait_for(|event| match event {
        ServerEvent::SessionChanged(summary) => summary.pinned.then_some(summary),
        _ => None,
    });
    assert_eq!(
        (changed.id, changed.title.as_str()),
        (first, "A better name")
    );
    app.ask(ClientRequest::RenameSession {
        session: first,
        title: "  ".into(),
    });
    app.ask(ClientRequest::DeleteSession(second));
    let deleted = app.wait_for(|event| match event {
        ServerEvent::SessionDeleted(id) => Some(id),
        _ => None,
    });
    assert_eq!(deleted, second);
    app.quit();

    let app = App::start(folder.path().into(), &keys);
    let [left] = &app.welcome.sessions[..] else {
        panic!("one session is left");
    };
    assert_eq!((left.id, left.pinned), (first, true));
    assert_eq!(left.title, "A better name");
    app.quit();
}

#[test]
fn a_session_deleted_while_it_works_stays_deleted() {
    let folder = TestFolder::new("hub-delete");
    let endless = vec!["word "; 400];
    let slow = Reply::answer(&endless).slowly(Duration::from_millis(10));
    let model = FakeModel::start(vec![slow]);
    let app = App::start(folder.path().into(), &MemoryKeys::default());
    app.connect(&model);
    let session = app.new_session();
    app.say(session, "Talk");
    app.wait_until(Activity::Working);
    app.ask(ClientRequest::DeleteSession(session));
    app.wait_for(|event| matches!(event, ServerEvent::SessionDeleted(_)).then_some(()));
    app.quit();
    let left = std::fs::read_dir(folder.path().join("sessions")).unwrap();
    assert_eq!(left.count(), 0);
}
