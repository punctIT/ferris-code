use common::{Effort, Thinking};

use crate::provider::Usage;
use crate::turn::tests::*;

#[test]
fn claude_works_with_the_same_tools() {
    let folder = project("turn-claude");
    let thinking = json!({ "type": "thinking", "thinking": "", "signature": "sig" });
    let input = json!({ "path": "src/settings.rs" });
    let call = json!({ "type": "tool_use", "id": "t1", "name": "read_file", "input": input });
    let model = FakeModel::start(vec![
        Reply::claude(&[thinking.clone(), call.clone()], "tool_use")
            .header("anthropic-ratelimit-input-tokens-limit: 30000"),
        Reply::claude(&[json!({ "type": "text", "text": "Found it" })], "end_turn"),
    ]);
    let history = vec![ChatMessage::system("Be brief."), ChatMessage::user("Look")];
    let person = Person::default();
    let task = with_tools(task(Api::Claude, &model, history), &folder);
    let outcome = play(&task, &person).unwrap();
    assert_eq!(outcome.context.unwrap(), 150);
    assert_eq!(person.heard(), "Found it");
    let seen = person.seen();
    let limits = seen.iter().find_map(|progress| match progress {
        Progress::Limits(limits) => limits.first(),
        _ => None,
    });
    assert_eq!(limits.map(|limit| limit.most), Some(30_000));
    let used = Usage {
        sent: 140,
        reused: 100,
        answered: 10,
    };
    assert!(seen.contains(&Progress::Used(used)));

    let request = &model.requests()[0];
    assert_eq!(request.path.split('?').next(), Some("/v1/messages"));
    assert_eq!(request.header("authorization"), Some("Bearer key_test"));
    let beta = request.header("anthropic-beta").unwrap();
    assert!(beta.contains("server-side-fallback"));
    let first = body(&model, 0);
    assert_eq!(first["system"], "Be brief.");
    assert_eq!(first["fallbacks"], "default");
    assert_eq!(first["max_tokens"], 8192);
    assert_eq!(first["cache_control"]["type"], "ephemeral");
    assert_eq!(first["tools"][0]["eager_input_streaming"], true);
    let second = body(&model, 1);
    assert_eq!(second["messages"][1]["content"], json!([thinking, call]));
    let result = &second["messages"][2]["content"][0];
    assert_eq!(result["tool_use_id"], "t1");
    assert!(
        result["content"]
            .as_str()
            .unwrap()
            .contains("settings.toml")
    );
}

#[test]
fn what_claude_declines_is_not_kept() {
    let text = json!({ "type": "text", "text": "Well" });
    let model = FakeModel::start(vec![Reply::claude(&[text], "refusal")]);
    let person = Person::default();
    let task = task(Api::Claude, &model, vec![ChatMessage::user("Hi")]);
    assert_eq!(play(&task, &person), Err(Failure::Declined));
    assert_eq!(person.heard(), "");
    let said = |p: &Progress| matches!(p, Progress::Said(_));
    assert!(!person.seen().iter().any(said));
}

#[test]
fn claude_explains_what_went_wrong() {
    let fail = |status: u16, kind: &str, message: &str| {
        let error = json!({ "type": kind, "message": message });
        let body = json!({ "type": "error", "error": error }).to_string();
        let model = FakeModel::start(vec![Reply::status(status, &body)]);
        let task = task(Api::Claude, &model, vec![ChatMessage::user("Hi")]);
        play(&task, &Person::default()).unwrap_err()
    };
    let key = fail(401, "authentication_error", "invalid x-api-key");
    assert_eq!(key, Failure::KeyRejected);
    let broke = "Your credit balance is too low";
    let failure = fail(400, "invalid_request_error", broke);
    assert_eq!(failure, Failure::Refused(broke.into()));
    let long = fail(400, "invalid_request_error", "prompt is too long: 9 > 8");
    assert_eq!(long, Failure::TooLarge);
}

#[test]
fn claude_lists_its_models() {
    let model = FakeModel::start(Vec::new());
    let entry = |id: &str, lifecycle: &str| {
        let can = |yes: bool| json!({ "supported": yes });
        let types = json!({ "adaptive": can(true), "enabled": can(false),
            "disabled": can(id == "claude-opus-4-8"), "between_tools": can(false) });
        let effort = json!({ "supported": true, "low": can(true), "medium": can(true),
            "high": can(true), "xhigh": can(true), "max": can(true) });
        let context = json!({ "supported": true, "clear_thinking_20251015": null,
            "clear_tool_uses_20250919": null, "compact_20260112": null });
        let capabilities = json!({
            "batch": can(true), "citations": can(true), "code_execution": can(true),
            "context_management": context, "effort": effort, "image_input": can(true),
            "pdf_input": can(true), "structured_outputs": can(true),
            "thinking": { "supported": true, "types": types },
        });
        json!({
            "type": "model", "id": id, "display_name": "Claude Opus 5.6",
            "created_at": "2026-12-01T00:00:00Z", "max_input_tokens": 1_000_000,
            "max_tokens": 128_000, "lifecycle": lifecycle, "deprecated_at": null,
            "retires_at": null, "line": "opus", "capabilities": capabilities,
        })
    };
    let list = json!({
        "data": [
            entry("claude-opus-5-6", "active"),
            entry("claude-opus-4-8", "active"),
            entry("claude-old", "retired"),
        ],
        "has_more": false, "first_id": null, "last_id": null,
    });
    model
        .set_models(Reply::status(200, &list.to_string()).header("content-type: application/json"));
    let endpoint = task(Api::Claude, &model, Vec::new()).model.endpoint;
    let provider = Provider::new().unwrap();
    let models = runtime().block_on(provider.models(&endpoint)).unwrap();
    assert_eq!(models.len(), 2);
    assert_eq!(models[0].thinking, Thinking::Always);
    assert_eq!(models[0].efforts, Effort::between(Effort::Low, Effort::Max));
    assert_eq!(models[1].thinking, Thinking::Optional);
    assert_eq!(models[0].name.as_deref(), Some("Claude Opus 5.6"));
    assert_eq!(models[0].context_window, Some(1_000_000));
    assert_eq!(models[0].longest_answer, Some(128_000));
}
