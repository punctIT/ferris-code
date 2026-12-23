use std::collections::BTreeMap;
use std::future::Future;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use common::Origin;
use serde_json::{Value, json};
use tokio::runtime::{Builder, Runtime};
use tokio::time::timeout;

use super::*;
use crate::fake::{FakeModel, Reply, TestFolder, mcp};
use crate::provider::{Key, Provider};

const PATIENCE: Duration = Duration::from_secs(30);

#[test]
fn pretends_to_be_a_server() {
    let _ = mcp::pretends();
}

pub fn pretended(kind: &str) -> Place {
    let this = std::env::current_exe().unwrap();
    let args = [
        "--exact",
        "mcp::tests::pretends_to_be_a_server",
        "--nocapture",
    ];
    let env = [(mcp::KIND, kind), ("NOTE", "here")];
    Place::Program {
        command: this.display().to_string(),
        args: args.map(str::to_owned).into(),
        env: env.map(|(n, v)| (n.to_owned(), Key::new(v))).into(),
    }
}

fn runtime() -> Runtime {
    Builder::new_current_thread().enable_all().build().unwrap()
}

fn soon<T>(runtime: &Runtime, work: impl Future<Output = T>) -> T {
    let done = runtime.block_on(async { timeout(PATIENCE, work).await });
    done.expect("it takes too long")
}

fn wanted(place: Place, allowance: Allowance) -> Wanted {
    Wanted {
        definition: Definition {
            name: "notes".into(),
            origin: Origin::Personal,
            place,
        },
        allowance,
    }
}

pub(super) struct Scene {
    pub(super) servers: Servers,
    told: Arc<AtomicUsize>,
    runtime: Runtime,
}

impl Scene {
    fn new(folder: Option<PathBuf>, place: Place, allowance: Allowance) -> Self {
        Self::with(Logins::default(), folder, place, allowance)
    }

    pub(super) fn with(
        logins: Logins,
        folder: Option<PathBuf>,
        place: Place,
        allowance: Allowance,
    ) -> Self {
        let runtime = runtime();
        let told = Arc::new(AtomicUsize::new(0));
        let tell = told.clone();
        let tell = move || {
            tell.fetch_add(1, Ordering::SeqCst);
        };
        let provider = Provider::new().unwrap();
        let servers = Servers::new(folder, &provider, logins, runtime.handle().clone(), tell);
        servers.update(vec![wanted(place, allowance)]);
        Self {
            servers,
            told,
            runtime,
        }
    }

    pub(super) fn server(&self) -> Arc<Server> {
        self.servers.all()[0].clone()
    }

    pub(super) fn started(&self) -> State {
        let server = self.server();
        server.start();
        self.settled(|state| !matches!(state, State::Starting))
    }

    pub(super) fn settled(&self, wanted: impl FnMut(&State) -> bool) -> State {
        let mut news = self.server().news();
        soon(&self.runtime, async {
            news.wait_for(wanted).await.unwrap().clone()
        })
    }

    pub(super) fn names(&self) -> Vec<String> {
        let tools = self.servers.tools();
        tools.iter().map(|tool| tool.name.clone()).collect()
    }

    pub(super) fn call(&self, name: &str, input: &Value) -> Result<Answer, Problem> {
        let tools = self.servers.tools();
        let tool = tools.iter().find(|tool| tool.name == name).unwrap();
        soon(&self.runtime, self.server().call(tool, input))
    }
}

fn said(text: &str) -> Result<Answer, Problem> {
    Ok(Answer {
        text: text.into(),
        failed: false,
        pictures: Vec::new(),
    })
}

const TOOLS: [&str; 5] = ["find_note", "add_note", "learn", "crash", "wait"];

#[test]
fn programs_of_every_age_are_understood() {
    let test = TestFolder::new("mcp-ages");
    test.write("app/a.txt", "");
    let folder = test.path().join("app");
    let ages: Vec<_> = ["modern", "legacy", "strict", "silent"]
        .into_iter()
        .map(|kind| {
            let folder = folder.clone();
            std::thread::spawn(move || {
                let scene = Scene::new(Some(folder), pretended(kind), Allowance::Given);
                assert!(matches!(scene.started(), State::Ready(_)), "{kind}");
                assert_eq!(scene.names(), TOOLS, "{kind}");
                let found = scene.call("find_note", &json!({ "text": "măr" }));
                assert_eq!(found, said("Found: măr in app here"), "{kind}");
                let about = scene.servers.about();
                assert_eq!(about.is_some(), kind == "modern", "{kind}");
                let empty = scene.call("add_note", &json!({})).unwrap();
                assert!(empty.failed && empty.text.contains("needs a text"));
            })
        })
        .collect();
    for age in ages {
        age.join().unwrap();
    }
}

#[test]
fn a_server_that_learns_or_stops_is_noticed() {
    let scene = Scene::new(None, pretended("legacy"), Allowance::Given);
    scene.started();
    assert_eq!(scene.call("learn", &json!({})), said("Learned"));
    scene.settled(|state| matches!(state, State::Ready(ready) if ready.tools.len() == 6));
    assert!(scene.names().contains(&"shout".to_owned()));
    let end = scene.call("crash", &json!({})).unwrap_err();
    let Problem::Closed(words) = &end else {
        panic!("not closed: {end:?}");
    };
    assert_eq!(
        words[..],
        ["cannot find the settings, going on without them"]
    );
    scene.settled(|state| matches!(state, State::Resting));
    assert!(scene.names().is_empty());
    assert!(matches!(scene.started(), State::Ready(_)));
}

#[test]
fn a_program_that_fails_says_why() {
    let scene = Scene::new(None, pretended("broken"), Allowance::Given);
    let State::Failed { why, words } = scene.started() else {
        panic!("it can't be ready");
    };
    assert_eq!(why, "It stopped by itself.");
    assert_eq!(words, ["cannot find the settings, going on without them"]);
    let missing = Place::Program {
        command: "no-such-program".into(),
        args: Vec::new(),
        env: BTreeMap::new(),
    };
    let scene = Scene::new(None, missing, Allowance::Given);
    let state = scene.started();
    assert!(
        matches!(&state, State::Failed { why, .. } if why == "no-such-program isn't installed on this computer.")
    );
}

#[test]
fn nothing_starts_without_a_yes() {
    let scene = Scene::new(None, pretended("modern"), Allowance::Wanted);
    let server = scene.server();
    server.start();
    assert!(matches!(server.state(), State::Resting) && server.has_to_ask());
    server.refuse_for_now();
    assert!(!server.has_to_ask());
    server.allow_for_now();
    assert!(matches!(scene.started(), State::Ready(_)));
    let same = wanted(pretended("modern"), Allowance::Wanted);
    scene.servers.update(vec![same]);
    assert!(matches!(server.state(), State::Ready(_)));
    let off = wanted(pretended("modern"), Allowance::Off);
    scene.servers.update(vec![off]);
    assert!(matches!(server.state(), State::Resting));
    server.start();
    assert!(matches!(server.state(), State::Resting));
    assert!(scene.told.load(Ordering::SeqCst) >= 4);
}

#[test]
fn a_changed_server_takes_the_place_of_the_old_one() {
    let scene = Scene::new(None, pretended("modern"), Allowance::Given);
    let old = scene.server();
    scene.started();
    let other = wanted(pretended("legacy"), Allowance::Given);
    scene.servers.update(vec![other]);
    assert!(matches!(old.state(), State::Resting));
    assert!(!Arc::ptr_eq(&old, &scene.server()));
    scene.servers.update(Vec::new());
    assert!(scene.servers.all().is_empty());
}

pub(super) fn at(url: String, headers: &[(&str, &str)]) -> Place {
    let headers = headers.iter();
    Place::Address {
        url,
        headers: headers.map(|(n, v)| (n.to_string(), Key::new(v))).collect(),
    }
}

fn json(body: &Value) -> Reply {
    Reply::status(200, &body.to_string()).header("content-type: application/json")
}

fn result(id: u64, result: Value) -> Value {
    json!({ "jsonrpc": "2.0", "id": id, "result": result })
}

fn a_tool() -> Value {
    json!({ "name": "find", "description": "Finds", "inputSchema": { "type": "object",
        "properties": { "where": { "type": "string", "x-mcp-header": "Place" } } } })
}

fn method(body: &str) -> String {
    let body: Value = serde_json::from_str(body).unwrap();
    body["method"].as_str().unwrap_or("reply").to_owned()
}

#[test]
fn a_modern_address_gets_the_headers_it_needs() {
    let model = FakeModel::start(vec![
        json(&result(1, json!({ "supportedVersions": ["2026-07-28"] }))),
        json(&result(2, json!({ "tools": [a_tool()] }))),
        json(&result(
            3,
            json!({ "content": [{ "type": "text", "text": "Here" }] }),
        )),
    ]);
    let place = at(model.url(), &[("Authorization", "Bearer hunter2")]);
    let scene = Scene::new(None, place, Allowance::Given);
    assert!(matches!(scene.started(), State::Ready(_)));
    let input = json!({ "where": "sus în pod" });
    assert_eq!(scene.call("find", &input), said("Here"));
    let asked = model.requests();
    assert_eq!(asked.len(), 3);
    for asked in &asked {
        assert_eq!(asked.header("authorization"), Some("Bearer hunter2"));
        assert_eq!(asked.header("mcp-protocol-version"), Some("2026-07-28"));
        assert_eq!(
            asked.header("mcp-method"),
            Some(method(&asked.body).as_str())
        );
    }
    let call = &asked[2];
    assert_eq!(call.header("mcp-name"), Some("find"));
    assert_eq!(
        call.header("mcp-param-place"),
        Some("=?base64?c3VzIMOubiBwb2Q=?=")
    );
    let body: Value = serde_json::from_str(&call.body).unwrap();
    assert_eq!(body["params"]["arguments"], input);
    assert_eq!(
        body["params"]["_meta"]["io.modelcontextprotocol/protocolVersion"],
        "2026-07-28"
    );
}

#[test]
fn an_older_address_keeps_a_session_and_starts_again_when_it_is_lost() {
    let hello = |id, session: &str| {
        json(&result(
            id,
            json!({ "protocolVersion": "2025-06-18", "capabilities": {} }),
        ))
        .header(&format!("mcp-session-id: {session}"))
    };
    let events = format!(
        "event: message\ndata: {}\n\ndata: {}\n\n",
        json!({ "jsonrpc": "2.0", "id": "p", "method": "ping" }),
        result(3, json!({ "tools": [a_tool()] })),
    );
    let model = FakeModel::start(vec![
        Reply::status(
            400,
            r#"{"jsonrpc":"2.0","error":{"code":-32000,"message":"No session"}}"#,
        ),
        hello(2, "one"),
        Reply::status(202, ""),
        Reply::status(200, &events).header("content-type: text/event-stream"),
    ]);
    model.reply_to("\"id\":\"p\"", Reply::status(202, ""));
    let scene = Scene::new(None, at(model.url(), &[]), Allowance::Given);
    assert!(matches!(scene.started(), State::Ready(_)));
    model.reply(Reply::status(404, ""));
    model.reply(hello(5, "two"));
    model.reply(Reply::status(202, ""));
    model.reply(json(&result(6, json!({ "content": [] }))));
    let answer = scene.call("find", &json!({ "where": "a" })).unwrap();
    assert!(answer.text.contains("nothing"));
    let asked = model.requests();
    let asked: Vec<_> = asked
        .iter()
        .filter(|a| method(&a.body) != "reply")
        .collect();
    let seen: Vec<_> = asked
        .iter()
        .map(|a| (method(&a.body), a.header("mcp-session-id").unwrap_or("-")))
        .collect();
    let seen: Vec<_> = seen.iter().map(|(m, s)| (m.as_str(), *s)).collect();
    assert_eq!(
        seen,
        [
            ("server/discover", "-"),
            ("initialize", "-"),
            ("notifications/initialized", "one"),
            ("tools/list", "one"),
            ("tools/call", "one"),
            ("initialize", "-"),
            ("notifications/initialized", "two"),
            ("tools/call", "two"),
        ]
    );
    assert_eq!(asked[3].header("mcp-protocol-version"), Some("2025-06-18"));
    assert_eq!(asked[6].header("mcp-param-place"), None);
}

#[test]
fn an_address_that_does_not_work_says_why() {
    let why = |place: Place| {
        let scene = Scene::new(None, place, Allowance::Given);
        match scene.started() {
            State::Failed { why, .. } => why,
            _ => panic!("it can't be ready"),
        }
    };
    let closed = FakeModel::start(Vec::new());
    closed.close();
    assert!(why(at(closed.url(), &[])).contains("can't be reached"));
    let model = FakeModel::start(vec![Reply::status(401, "")]);
    assert_eq!(why(at(model.url(), &[])), "It needs a key.");
    model.reply(Reply::status(401, ""));
    let place = at(model.url(), &[("Authorization", "Bearer old")]);
    assert_eq!(why(place), "It doesn't accept the key.");
    model.reply(Reply::status(404, "Not here"));
    model.reply(Reply::status(404, "Not here"));
    assert!(why(at(model.url(), &[])).contains("no MCP server"));
    let newer =
        json!({ "jsonrpc": "2.0", "id": 1, "result": { "supportedVersions": ["2030-01-01"] } });
    model.reply(json(&newer));
    assert!(why(at(model.url(), &[])).contains("doesn't know"));
    let far = "http://mcp.example.com/mcp".to_owned();
    let place = at(far, &[("Authorization", "Bearer x")]);
    assert!(why(place).contains("https://"));
    assert!(why(at("mcp.example.com".into(), &[])).contains("https://"));
}
