use agent::fake::{FakeModel, Reply, TestFolder};
use common::{Activity, ClientRequest, LimitOf, ProviderKind, ProviderUsage, ServerEvent, Spent};

use crate::sessions::tests::App;
use crate::storage::MemoryKeys;

fn usage(app: &App) -> Vec<ProviderUsage> {
    app.ask(ClientRequest::ReadUsage);
    app.wait_for(|event| match event {
        ServerEvent::UsageRead(usage) => Some(usage),
        _ => None,
    })
}

#[test]
fn what_was_used_is_counted_and_kept() {
    let folder = TestFolder::new("spending");
    let keys = MemoryKeys::default();
    let model = FakeModel::start(vec![
        Reply::answer(&["Hello"])
            .header("x-ratelimit-limit-requests: 100")
            .header("x-ratelimit-remaining-requests: 97")
            .header("x-ratelimit-reset-requests: 1h"),
        Reply::answer(&["Hello again"]),
    ]);
    let app = App::start(folder.path().into(), &keys);
    app.connect(&model);
    assert!(usage(&app).iter().all(|p| p.week().is_nothing()));
    let session = app.new_session();
    for text in ["Hi", "Hi again"] {
        app.say(session, text);
        app.wait_until(Activity::Done);
    }
    app.quit();

    let app = App::start(folder.path().into(), &keys);
    let twice = Spent {
        requests: 2,
        sent: 80,
        reused: 0,
        answered: 20,
    };
    let known = usage(&app);
    let groq = known
        .iter()
        .find(|p| p.provider == ProviderKind::Groq)
        .unwrap();
    assert_eq!((groq.today(), groq.week()), (twice, twice));
    let limit = groq.limits[0].limits[0];
    assert_eq!((limit.of, limit.left), (LimitOf::RequestsPerDay, 97));
    app.ask(ClientRequest::OpenSession(session));
    let spent = app.wait_for(|event| match event {
        ServerEvent::SessionOpened { details, .. } => Some(details.spent),
        _ => None,
    });
    assert_eq!(spent.len(), 1);
    assert_eq!(
        (spent[0].provider, spent[0].spent),
        (ProviderKind::Groq, twice)
    );
    app.quit();
}
