use agent::fake::picture;
use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use common::{ToolCall, ToolKind, ToolOutput, data};
use serde_json::json;

use crate::sessions::tests::*;

const WRITES: &str = "openrouter/some/writer";
const DRAWS: &str = "openrouter/some/image-1";

fn made() -> Reply {
    let data = STANDARD.encode(picture(24, 16));
    Reply::status(200, &json!({ "data": [{ "b64_json": data }] }).to_string())
}

fn connected(folder: &TestFolder, model: &FakeModel) -> App {
    let app = App::start(folder.path().to_owned(), &MemoryKeys::default());
    let list = json!({ "data": [
        { "id": "some/writer", "supported_parameters": ["tools"] },
        { "id": "some/image-1", "name": "Some: Image 1" },
        { "id": "other/image-9" },
    ] });
    model.set_models(Reply::status(200, &list.to_string()));
    model.reply(Reply::status(200, "{}"));
    app.ask(ClientRequest::UpdateProvider(ProviderUpdate {
        kind: ProviderKind::OpenRouter,
        enabled: true,
        api_key: Some("sk-or-0123456789".into()),
        base_url: model.url(),
    }));
    let models = app.wait_for(|event| match event {
        ServerEvent::Models { models, .. } if !models.is_empty() => Some(models),
        _ => None,
    });
    let known = models.iter().map(|m| (m.id.as_str(), m.draws));
    let known: Vec<_> = known.collect();
    let expected = [
        (WRITES, false),
        (DRAWS, true),
        ("openrouter/other/image-9", true),
    ];
    assert_eq!(known, expected);
    app
}

fn say_to(app: &App, model: &str, session: SessionId, text: &str) {
    let mut how = how(PermissionMode::default());
    how.choice.model = model.into();
    app.ask(ClientRequest::SendPrompt {
        session,
        text: text.into(),
        pictures: Vec::new(),
        how,
    });
}

#[test]
fn a_picture_appears_in_the_chat_and_stays_there() {
    let folder = TestFolder::new("service-drawn");
    let model = FakeModel::start(Vec::new());
    let app = connected(&folder, &model);
    let session = app.new_session();
    model.reply(made());
    say_to(&app, DRAWS, session, "A crab");
    app.wait_until(Activity::Done);
    let messages = app.messages(session);
    let Block::Picture(shown) = &messages[1].1[0] else {
        panic!("not a picture: {messages:?}");
    };
    assert_eq!((shown.name.as_str(), shown.width), ("A crab", 24));
    let kept = data::pictures_in(folder.path()).join(&shown.file);
    assert_eq!(std::fs::read(kept).unwrap(), picture(24, 16));

    let wish = json!({ "prompt": "A blue crab", "change_last": true });
    model.reply(Reply::calls(&[], &[("make_picture", wish)]));
    model.reply(made());
    model.reply(Reply::answer(&["Blue now."]));
    say_to(&app, WRITES, session, "Make it blue");
    app.wait_until(Activity::Done);
    let messages = app.messages(session);
    let blocks = &messages[3].1;
    let Block::Tool(ToolCall { kind, output, .. }) = &blocks[0] else {
        panic!("not a tool: {blocks:?}");
    };
    assert_eq!(*kind, ToolKind::Draw);
    assert!(matches!(output, ToolOutput::Picture(_)));
    assert_eq!(blocks[1], Block::Text("Blue now.".into()));
    let asked = model.requests();
    let drawn = asked.iter().rfind(|asked| asked.path.ends_with("/images"));
    let drawn = &drawn.unwrap().body;
    assert!(drawn.contains("some/image-1") && drawn.contains("input_references"));
    app.quit();
}

#[test]
fn a_model_that_only_draws_works_only_in_chats() {
    let folder = TestFolder::new("service-drawn-project");
    folder.write("app/a.txt", "a");
    let model = FakeModel::start(Vec::new());
    let app = connected(&folder, &model);
    let project = app.new_project(folder.path().join("app"));
    say_to(&app, DRAWS, project, "A crab");
    app.wait_for(|event| match event {
        ServerEvent::MessageStarted { message, .. } => {
            (message.role == Role::Assistant).then_some(())
        }
        _ => None,
    });
    let messages = app.messages(project);
    assert!(notice(&messages).contains("works only in chats"));
    app.quit();
}
