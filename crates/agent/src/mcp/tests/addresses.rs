use crate::mcp::tests::*;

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
