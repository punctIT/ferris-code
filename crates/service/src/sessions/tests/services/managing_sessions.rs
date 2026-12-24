use common::FolderAccess;

use crate::sessions::tests::project::changing::{Work, write};
use crate::sessions::tests::*;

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

#[test]
fn a_folder_that_lost_its_trust_is_left_alone() {
    let replies = vec![write("b.txt", "late"), Reply::answer(&["Two"])];
    let work = Work::new("distrust", replies);
    let folder = work.folder.path().join("app").display().to_string();
    let read = |request: ClientRequest| {
        work.app.ask(request);
        let mut listed = work.app.wait_for(|event| match event {
            ServerEvent::WorkspacesRead(list) => Some(list),
            _ => None,
        });
        assert_eq!(listed.len(), 1);
        listed.remove(0)
    };
    let known = read(ClientRequest::ReadWorkspaces);
    assert_eq!((&known.folder, known.is_listed), (&folder, true));
    assert_eq!(known.access, FolderAccess::Trusted);
    assert_eq!(known.sessions, [work.session]);
    assert!(known.used.is_some());

    work.app.say(work.session, "Write it");
    work.app.wait_for_ask();

    let known = read(ClientRequest::DistrustFolder(folder.clone()));
    assert_eq!(known.access, FolderAccess::Untrusted);
    work.app.say(work.session, "Look around");
    let told = work.app.messages(work.session);
    let Some(Block::Notice(why)) = told.last().and_then(|(_, blocks)| blocks.last()) else {
        panic!("it says why nothing was done");
    };
    assert!(why.text.contains("Workspaces"));
    assert_eq!(work.model.requests().len(), 1);
    assert!(!work.folder.path().join("app/b.txt").exists());

    work.app.ask(ClientRequest::TrustFolder(folder));
    work.app.retry(work.session);
    work.is_now(work.session, Activity::Done);
    assert_eq!(work.model.requests().len(), 2);
    work.app.quit();
}

#[test]
fn a_window_hears_only_the_words_of_what_it_shows() {
    let folder = TestFolder::new("shown");
    let model = FakeModel::start(vec![Reply::answer(&["All", " good"])]);
    let app = App::start(folder.path().to_owned(), &MemoryKeys::default());
    app.connect(&model);
    let (first, second) = (app.new_session(), app.new_session());
    app.say(first, "How is it?");
    let mut words = 0;
    app.wait_for(|event| {
        words += usize::from(event.only_where_open() == Some(first));
        let ServerEvent::ActivityChanged { session, activity } = event else {
            return None;
        };
        (session == first && activity == Activity::Done).then_some(())
    });
    assert_eq!(words, 0);
    let whole = [user("How is it?"), assistant("All good")];
    assert_eq!(app.messages(first), whole);
    assert!(app.messages(second).is_empty());
    app.quit();
}
