use serde_json::{Value, json};
use tokio::runtime::Builder;

use super::*;
use crate::fake::{FakeModel, Reply};

const EXA: SearchEngine = SearchEngine::Exa;

fn ask(
    engine: SearchEngine,
    key: Option<&str>,
    reply: Reply,
) -> (Result<Vec<Found>, String>, FakeModel) {
    let site = FakeModel::start(vec![reply]);
    let engine = Engine::new(engine, key.map(Key::new)).unwrap();
    let engine = engine.moved_to(format!("{}/search", site.address()));
    let runtime = Builder::new_current_thread().enable_all().build().unwrap();
    (runtime.block_on(engine.find("pathlib docs", 3)), site)
}

fn sent(site: &FakeModel) -> Value {
    serde_json::from_str(&site.requests()[0].body).unwrap()
}

fn found(title: &str, address: &str, text: &str) -> Found {
    Found {
        title: title.into(),
        address: address.into(),
        text: text.into(),
    }
}

#[test]
fn exa_answers_without_a_key() {
    let text = "Title: pathlib\nURL: https://docs.python.org/pathlib\nPublished: 2026\nAuthor: N/A\nHighlights:\nPaths as objects\nTitle: not a new one\n\n---\n\nTitle: A guide\nURL: https://x.org/guide\nText: \nRead me";
    let result = json!({ "content": [{ "type": "text", "text": text }] });
    let answer = json!({ "jsonrpc": "2.0", "id": 1, "result": result });
    let expected = [
        found(
            "pathlib",
            "https://docs.python.org/pathlib",
            "Paths as objects\nTitle: not a new one",
        ),
        found("A guide", "https://x.org/guide", "Read me"),
    ];
    let as_events = format!("event: message\ndata: {answer}\n\n");
    for (kind, body) in [
        ("text/event-stream", as_events),
        ("application/json", answer.to_string()),
    ] {
        let (list, site) = ask(EXA, None, Reply::page(kind, &body));
        assert_eq!(list.unwrap(), expected);
        let sent = sent(&site);
        assert_eq!(sent["params"]["name"], "web_search_exa");
        assert_eq!(sent["params"]["arguments"]["query"], "pathlib docs");
        assert!(site.requests()[0].header("x-api-key").is_none());
    }
}

#[test]
fn every_engine_gets_its_key_and_is_understood() {
    let one = json!({ "title": " Docs ", "url": "https://x.org" });
    let with = |name: &str, text: Value| {
        let mut one = one.clone();
        one[name] = text;
        json!([one, { "title": "No address" }])
    };
    let exa = json!({ "results": with("highlights", json!(["Hello", "there"])) });
    let (list, site) = ask(EXA, Some("k"), Reply::status(200, &exa.to_string()));
    assert_eq!(
        list.unwrap(),
        [found("Docs", "https://x.org", "Hello\nthere")]
    );
    assert_eq!(site.requests()[0].header("x-api-key"), Some("k"));

    let tavily = json!({ "results": with("content", json!("Hello")) });
    let reply = Reply::status(200, &tavily.to_string());
    let (list, site) = ask(SearchEngine::Tavily, Some("tvly-k"), reply);
    assert_eq!(list.unwrap(), [found("Docs", "https://x.org", "Hello")]);
    assert_eq!(
        site.requests()[0].header("authorization"),
        Some("Bearer tvly-k")
    );
    assert_eq!(sent(&site)["max_results"], 3);

    let brave = json!({ "web": { "results": with("description", json!("Hello")) } });
    let reply = Reply::status(200, &brave.to_string());
    let (list, site) = ask(SearchEngine::Brave, Some("BSA"), reply);
    assert_eq!(list.unwrap(), [found("Docs", "https://x.org", "Hello")]);
    let asked = &site.requests()[0];
    assert_eq!(asked.header("x-subscription-token"), Some("BSA"));
    assert!(asked.path.contains("q=pathlib") && asked.path.contains("count=3"));
}

#[test]
fn what_goes_wrong_is_explained() {
    let why = |key, reply| ask(EXA, key, reply).0.unwrap_err();
    assert!(why(None, Reply::status(429, "")).starts_with("The free searches are used up"));
    assert!(why(Some("k"), Reply::status(401, "")).contains("doesn't accept the saved key"));
    assert!(why(Some("k"), Reply::status(402, "")).contains("used up (402)"));
    assert!(why(Some("k"), Reply::status(200, "<html>")).contains("isn't JSON"));
    let refused = json!({ "jsonrpc": "2.0", "id": 1, "error": { "code": -1, "message": "no" } });
    assert!(why(None, Reply::status(200, &refused.to_string())).contains("went wrong"));
    assert!(Engine::new(SearchEngine::Tavily, None).is_none());
}
