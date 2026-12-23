use agent::fake::picture;
use common::{PageSeen, Picture, data};

use crate::sessions::tests::*;

fn show(app: &App, session: SessionId, text: &str, pictures: Vec<String>) {
    app.ask(ClientRequest::SendPrompt {
        session,
        text: text.into(),
        pictures,
        how: how(PermissionMode::default()),
    });
}

fn shown(message: &Message) -> Vec<&Picture> {
    let blocks = message.blocks.iter();
    let pictures = blocks.filter_map(|block| match block {
        Block::Picture(picture) => Some(picture),
        _ => None,
    });
    pictures.collect()
}

#[test]
fn a_picture_is_kept_with_the_session_until_it_is_deleted() {
    let folder = TestFolder::new("service-pictures");
    let keys = MemoryKeys::default();
    let model = FakeModel::start(vec![Reply::answer(&["Orange"])]);
    let app = App::start(folder.path().to_owned(), &keys);
    app.connect(&model);
    let session = app.new_session();

    let pasted = data::pasted_in(folder.path());
    std::fs::create_dir_all(&pasted).unwrap();
    let mine = folder.path().join("mine.png");
    for path in [&pasted.join("1.png"), &mine] {
        std::fs::write(path, picture(12, 8)).unwrap();
    }
    folder.write("notes.png", "not a picture");
    let paths = [
        pasted.join("1.png"),
        mine.clone(),
        folder.path().join("notes.png"),
    ];
    let paths = paths.map(|path| path.display().to_string());
    show(&app, session, "", paths.into());

    let problem = app.wait_for(|event| match event {
        ServerEvent::Error { message, .. } => Some(message),
        _ => None,
    });
    assert!(problem.starts_with("notes.png can't be shown"));
    let asked = app.wait_for(|event| match event {
        ServerEvent::MessageStarted { message, .. } => Some(message),
        _ => None,
    });
    let pictures = shown(&asked);
    assert_eq!(asked.blocks.len(), 2);
    assert_eq!(
        (pictures[0].width, pictures[0].name.as_str()),
        (12, "1.png")
    );
    app.wait_for(|event| match event {
        ServerEvent::ActivityChanged { activity, .. } => (activity == Activity::Done).then_some(()),
        _ => None,
    });
    assert!(mine.is_file() && !pasted.join("1.png").exists());
    let kept = data::pictures_in(folder.path()).join(&pictures[0].file);
    assert!(kept.is_file());
    assert!(model.requests()[0].body.contains("mine.png"));

    app.ask(ClientRequest::DeleteSession(session));
    app.wait_for(|event| matches!(event, ServerEvent::SessionDeleted(_)).then_some(()));
    assert!(!kept.exists());
}

#[test]
fn the_page_in_the_panel_is_seen_only_after_a_yes() {
    let folder = TestFolder::new("service-page-seen");
    let look = || Reply::calls(&[], &[("see_page", serde_json::json!({}))]);
    let model = FakeModel::start(vec![look(), Reply::answer(&["A shop"])]);
    let app = App::start(folder.path().join("data"), &MemoryKeys::default());
    app.connect(&model);
    let session = app.new_project(folder.path().to_owned());
    app.say(session, "How does it look?");
    app.wait_for(|event| {
        matches!(event, ServerEvent::PageWanted { session: id, wish } if id == session && !wish.picture)
            .then_some(())
    });

    let pasted = data::pasted_in(&folder.path().join("data"));
    std::fs::create_dir_all(&pasted).unwrap();
    let photo = pasted.join("page.png");
    std::fs::write(&photo, picture(12, 8)).unwrap();
    app.ask(ClientRequest::PageSeen {
        session,
        page: Ok(PageSeen {
            address: "http://localhost:3000/cart".into(),
            title: "Shop".into(),
            text: "Total: 41 lei".into(),
            picture: Some(photo.display().to_string()),
            ..PageSeen::default()
        }),
    });
    let ask = app.wait_for_ask();
    assert_eq!(model.requests().len(), 1);
    app.ask(ClientRequest::Reply {
        session,
        ask: ask.id,
        reply: AskReply::AllowOnce,
    });
    app.wait_until(Activity::Done);
    let told = &model.requests()[1].body;
    assert!(told.contains("Total: 41 lei") && told.contains("localhost:3000/cart"));
    assert!(!photo.exists());
}

#[test]
fn a_file_from_elsewhere_is_never_taken_for_the_page() {
    let folder = TestFolder::new("service-page-elsewhere");
    let look = Reply::calls(&[], &[("see_page", serde_json::json!({ "picture": true }))]);
    let model = FakeModel::start(vec![look, Reply::answer(&["Ok"])]);
    let app = App::start(folder.path().join("data"), &MemoryKeys::default());
    app.connect(&model);
    let session = app.new_project(folder.path().to_owned());
    app.say(session, "Look");
    app.wait_for(|event| matches!(event, ServerEvent::PageWanted { .. }).then_some(()));
    let mine = folder.path().join("mine.png");
    std::fs::write(&mine, picture(12, 8)).unwrap();
    app.ask(ClientRequest::PageSeen {
        session,
        page: Ok(PageSeen {
            address: "http://localhost:3000/".into(),
            text: "Hi".into(),
            picture: Some(mine.display().to_string()),
            ..PageSeen::default()
        }),
    });
    let ask = app.wait_for_ask();
    app.ask(ClientRequest::Reply {
        session,
        ask: ask.id,
        reply: AskReply::AllowOnce,
    });
    app.wait_until(Activity::Done);
    assert!(mine.is_file());
    assert!(model.requests()[1].body.contains("There is no picture"));
}
