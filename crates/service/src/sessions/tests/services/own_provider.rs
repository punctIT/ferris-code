use agent::fake::{FakeModel, Reply, TestFolder};
use common::{Activity, ClientRequest, OwnProvider, ProviderDraft, ProviderKind, ServerEvent};

use crate::sessions::tests::{App, assistant, user};
use crate::storage::MemoryKeys;

fn draft(name: &str, address: &str) -> ProviderDraft {
    ProviderDraft {
        instead_of: None,
        name: name.into(),
        base_url: address.into(),
        api_key: Some("own-key-123456".into()),
        own: OwnProvider::default(),
    }
}

impl App {
    fn save_own(&self, draft: ProviderDraft) -> Result<ProviderKind, String> {
        self.ask(ClientRequest::SaveOwnProvider(draft));
        self.wait_for(|event| match event {
            ServerEvent::OwnProviderSaved(kind) => Some(Ok(kind)),
            ServerEvent::OwnProviderRefused(why) => Some(Err(why)),
            _ => None,
        })
    }
}

#[test]
fn you_can_talk_with_a_provider_of_your_own() {
    let folder = TestFolder::new("own-provider-talk");
    let keys = MemoryKeys::default();
    let model = FakeModel::start(vec![Reply::answer(&["Hello"]), Reply::answer(&["Again"])]);
    model.offer(&["big"]);
    let app = App::start(folder.path().into(), &keys);
    let kind = app.save_own(draft("Studio", &model.address())).unwrap();
    app.until_offered("own-studio/big", true);
    let session = app.new_session();
    app.say_to(session, "own-studio/big", "Hi");
    app.wait_until(Activity::Done);
    let asked = model.requests().remove(0);
    assert_eq!(asked.header("authorization"), Some("Bearer own-key-123456"));
    assert_eq!(asked.path, "/v1/chat/completions");
    app.quit();

    let app = App::start(folder.path().into(), &keys);
    app.until_ready("own-studio/big");
    app.say_to(session, "own-studio/big", "Hi again");
    app.wait_until(Activity::Done);
    let talk = [
        user("Hi"),
        assistant("Hello"),
        user("Hi again"),
        assistant("Again"),
    ];
    assert_eq!(app.messages(session), talk);
    let taken = app.save_own(draft("studio", &model.address()));
    assert!(taken.unwrap_err().contains("already"));
    app.ask(ClientRequest::RemoveOwnProvider(kind));
    app.until_offered("own-studio/big", false);
    app.quit();
}

#[test]
fn a_local_model_loaded_with_more_room_is_noticed_at_once() {
    let folder = TestFolder::new("own-provider-window");
    let keys = MemoryKeys::default();
    let model = FakeModel::start(vec![Reply::answer(&["Hello"]), Reply::answer(&["Again"])]);
    let loaded_with = |tokens: u32| {
        let list = format!(r#"{{"data":[{{"id":"small","context_length":{tokens}}}]}}"#);
        model.set_models(Reply::status(200, &list));
    };
    let known = || std::fs::read_to_string(folder.path().join("providers.toml")).unwrap();
    loaded_with(4096);
    let app = App::start(folder.path().into(), &keys);
    let draft = ProviderDraft {
        api_key: None,
        ..draft("Studio", &model.address())
    };
    app.save_own(draft).unwrap();
    app.until_offered("own-studio/small", true);
    let session = app.new_session();
    app.say_to(session, "own-studio/small", "Hi");
    app.wait_until(Activity::Done);
    assert!(known().contains("4096"));
    let before = app.details(session).context_used;

    loaded_with(13_568);
    app.say_to(session, "own-studio/small", "Hi again");
    app.wait_until(Activity::Done);
    let known = known();
    assert!(known.contains("13568") && !known.contains("4096"));
    assert!(app.details(session).context_used < before / 2.0);
    app.quit();
}

#[test]
fn a_model_that_tells_how_much_it_reads_is_remembered() {
    let folder = TestFolder::new("own-provider-tells");
    let keys = MemoryKeys::default();
    let says = r#"{"error":{"message":"This model's maximum context length is 3000 tokens."}}"#;
    let answer = Reply::answer(&["Hello"]);
    let model = FakeModel::start(vec![Reply::status(400, says), answer]);
    model.set_models(Reply::status(200, r#"{"data":[{"id":"small"}]}"#));
    let known = || std::fs::read_to_string(folder.path().join("providers.toml")).unwrap();
    let start = || App::start(folder.path().into(), &keys);
    let app = start();
    app.save_own(draft("Studio", &model.address())).unwrap();
    app.until_offered("own-studio/small", true);
    assert!(!known().contains("context_window"));
    let session = app.new_session();
    app.say_to(session, "own-studio/small", "Hi");
    app.wait_until(Activity::Done);
    assert!(known().contains("context_window = 3000"));
    let used = app.details(session).context_used;
    assert!(used > 0.0);
    app.quit();

    let app = start();
    app.until_offered("own-studio/small", true);
    app.messages(session);
    assert_eq!(app.details(session).context_used, used);
    app.quit();
    assert!(known().contains("context_window = 3000"));
}
