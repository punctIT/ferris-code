use common::{Effort, Thinking};

use crate::provider::{Thought, Usage};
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

#[test]
fn openai_works_with_the_same_tools() {
    let folder = project("turn-openai");
    let thought = json!({ "type": "reasoning", "id": "rs_1", "encrypted_content": "x" });
    let call = json!({
        "type": "function_call", "id": "fc_1", "call_id": "c1", "name": "read_file",
        "arguments": r#"{"path":"src/settings.rs"}"#,
    });
    let part = json!({ "type": "output_text", "text": "Found it" });
    let text = json!({ "type": "message", "role": "assistant", "content": [part] });
    let model = FakeModel::start(vec![
        Reply::responses(&[thought.clone(), call.clone()])
            .header("x-ratelimit-limit-requests: 500")
            .header("x-ratelimit-limit-tokens: 30000"),
        Reply::responses(&[text]),
    ]);
    let history = vec![ChatMessage::system("Be brief."), ChatMessage::user("Look")];
    let person = Person::default();
    let task = with_tools(task(Api::Responses, &model, history), &folder);
    let outcome = play(&task, &person).unwrap();
    assert_eq!(outcome.context.unwrap(), 50);
    assert_eq!(person.heard(), "Found it");
    let seen = person.seen();
    let limits = seen.iter().find_map(|progress| match progress {
        Progress::Limits(limits) => Some(limits),
        _ => None,
    });
    let limits: Vec<_> = limits.unwrap().iter().map(|l| (l.of, l.most)).collect();
    let expected = [
        (LimitOf::RequestsPerMinute, 500),
        (LimitOf::TokensPerMinute, 30_000),
    ];
    assert_eq!(limits, expected);

    let request = &model.requests()[0];
    assert_eq!(request.path, "/v1/responses");
    assert_eq!(request.header("authorization"), Some("Bearer key_test"));
    let first = body(&model, 0);
    assert_eq!(first["instructions"], "Be brief.");
    assert_eq!(first["tools"][0]["strict"], false);
    assert!(first["tools"][0]["name"].is_string());
    let second = body(&model, 1);
    let input = second["input"].as_array().unwrap();
    assert_eq!(input[1..3], [thought, call]);
    assert_eq!(input[3]["call_id"], "c1");
    let output = input[3]["output"].as_str().unwrap();
    assert!(output.contains("settings.toml"));
}

#[test]
fn gemini_gets_its_signatures_back() {
    let folder = project("turn-gemini");
    let signature = json!({ "google": { "thought_signature": "sig" } });
    let input = json!({ "path": "src/settings.rs" });
    let model = FakeModel::start(vec![
        Reply::signed_call("read_file", &input, &signature),
        Reply::answer(&["Found it"]),
    ]);
    let person = Person::default();
    let history = vec![ChatMessage::user("Look")];
    let task = with_tools(task(Api::Gemini, &model, history), &folder);
    assert!(play(&task, &person).is_ok());
    assert_eq!(person.heard(), "Found it");

    let path = &model.requests()[1].path;
    assert_eq!(path, "/v1/openai/chat/completions");
    let second = body(&model, 1);
    let call = &second["messages"][1]["tool_calls"][0];
    assert_eq!(call["extra_content"], signature);
    let result = &second["messages"][2];
    assert_eq!(result["tool_call_id"], call["id"]);
    assert!(call["id"].as_str().is_some_and(|id| !id.is_empty()));
}

#[test]
fn a_wrong_google_key_is_told_apart_from_a_wrong_question() {
    let fail = |status: u16, error: Value| {
        let body = json!([{ "error": error }]).to_string();
        let model = FakeModel::start(vec![Reply::status(status, &body)]);
        let task = task(Api::Gemini, &model, vec![ChatMessage::user("Hi")]);
        play(&task, &Person::default()).unwrap_err()
    };
    let key = json!({
        "code": 400, "status": "INVALID_ARGUMENT",
        "message": "API key not valid. Please pass a valid API key.",
    });
    assert_eq!(fail(400, key), Failure::KeyRejected);
    let question = json!({
        "code": 400, "status": "INVALID_ARGUMENT", "message": "Unknown name",
    });
    let refused = Failure::Refused("Unknown name".into());
    assert_eq!(fail(400, question), refused);
}

#[test]
fn thinking_is_switched_the_way_each_provider_wants() {
    let sent_to = |api: Api, name: &str, thought: Option<Thought>| {
        let reply = match api {
            Api::Responses => {
                let part = json!({ "type": "output_text", "text": "Yes" });
                let text = json!({ "type": "message", "role": "assistant", "content": [part] });
                Reply::responses(&[text])
            }
            Api::Claude => Reply::claude(&[json!({ "type": "text", "text": "Yes" })], "end_turn"),
            _ => Reply::answer(&["Yes"]),
        };
        let model = FakeModel::start(vec![reply]);
        let mut task = task(api, &model, vec![ChatMessage::user("Hi")]);
        task.model.name = name.into();
        task.model.thought = thought;
        play(&task, &Person::default()).unwrap();
        body(&model, 0)
    };
    let sent = |api, thought| sent_to(api, "fake-1", thought);
    let on = Some(Thought::Usual);
    let brief = Some(Thought::At(Effort::Low));
    let most = Some(Thought::At(Effort::Max));
    let off = Some(Thought::Off);

    let groq = sent_to(Api::Groq, "qwen/qwen3.8-27b", on);
    assert_eq!(groq["reasoning_effort"], "medium");
    assert_eq!(groq["reasoning_format"], "parsed");
    assert_eq!(sent(Api::Groq, brief)["reasoning_effort"], "low");
    assert_eq!(sent(Api::Groq, off)["reasoning_effort"], "none");
    let other = sent_to(Api::Groq, "openai/gpt-oss-120b", brief);
    assert!(other["reasoning_format"].is_null());

    let template = |body: Value| body["chat_template_kwargs"]["enable_thinking"].clone();
    assert_eq!(template(sent(Api::ChatCompletions, on)), true);
    assert_eq!(template(sent(Api::ChatCompletions, off)), false);
    let less = sent(Api::ChatCompletions, brief);
    assert_eq!(less["chat_template_kwargs"]["reasoning_effort"], "low");
    assert_eq!(less["reasoning_effort"], "low");

    assert_eq!(sent(Api::Gemini, on)["reasoning_effort"], "medium");
    assert_eq!(sent(Api::Gemini, brief)["reasoning_effort"], "low");
    assert_eq!(sent(Api::Gemini, off)["reasoning_effort"], "none");

    let effort = |body: Value| body["reasoning"]["effort"].clone();
    assert_eq!(effort(sent(Api::Responses, on)), "medium");
    assert_eq!(effort(sent(Api::Responses, brief)), "low");
    assert_eq!(effort(sent(Api::Responses, off)), "none");
    assert_eq!(effort(sent(Api::Responses, most)), "max");

    let deep = sent(Api::DeepSeek, most);
    assert_eq!(deep["thinking"]["type"], "enabled");
    assert_eq!(deep["reasoning_effort"], "max");
    assert_eq!(sent(Api::Mistral, most)["reasoning_effort"], "max");
    assert_eq!(effort(sent(Api::OpenRouter, most)), "max");

    assert_eq!(sent(Api::Claude, on)["thinking"]["type"], "adaptive");
    assert_eq!(sent(Api::Claude, off)["thinking"]["type"], "disabled");
    let less = sent(Api::Claude, brief);
    assert_eq!(less["output_config"]["effort"], "low");
    assert_eq!(sent(Api::Claude, most)["output_config"]["effort"], "max");
    assert_eq!(less["thinking"]["type"], "adaptive");

    for api in [
        Api::Groq,
        Api::ChatCompletions,
        Api::Gemini,
        Api::Responses,
        Api::Claude,
    ] {
        let body = sent(api, None).to_string();
        for word in ["reasoning", "thinking", "effort", "chat_template_kwargs"] {
            assert!(!body.contains(word), "{api:?} {word}");
        }
    }
}

fn second_request(api: Api, thoughts: &[Value]) -> Value {
    let folder = project(&format!("turn-{api:?}"));
    let call = json!({ "tool_calls": [{ "index": 0, "id": "call_00_long", "type": "function",
        "function": { "name": "list_files", "arguments": "{}" } }] });
    let first = Reply::deltas(&[thoughts, &[call]].concat(), "tool_calls");
    let model = FakeModel::start(vec![first, Reply::answer(&["Done"])]);
    let person = Person::default();
    let mut task = with_tools(task(api, &model, vec![ChatMessage::user("Look")]), &folder);
    task.model.thought = Some(Thought::Usual);
    play(&task, &person).unwrap();
    assert!(person.heard().ends_with("Done"));
    assert_eq!(model.requests()[1].path, "/v1/chat/completions");
    body(&model, 1)
}

#[test]
fn deepseek_gets_its_thoughts_back() {
    let thoughts = ["Let me ", "look"].map(|part| json!({ "reasoning_content": part }));
    let sent = second_request(Api::DeepSeek, &thoughts);
    let answer = &sent["messages"][1];
    assert_eq!(answer["reasoning_content"], "Let me look");
    assert_eq!(answer["tool_calls"][0]["id"], "call_00_long");
    assert_eq!(sent["thinking"]["type"], "enabled");
}

#[test]
fn mistral_gets_its_thoughts_back() {
    let think = |text: &str| {
        let inside = json!([{ "type": "text", "text": text }]);
        json!({ "content": [{ "type": "thinking", "thinking": inside }] })
    };
    let said = json!({ "content": [{ "type": "text", "text": "I'll look." }] });
    let sent = second_request(Api::Mistral, &[think("Hm, "), think("yes"), said]);
    let answer = &sent["messages"][1];
    let expected = json!([
        { "type": "thinking", "thinking": [{ "type": "text", "text": "Hm, yes" }] },
        { "type": "text", "text": "I'll look." },
    ]);
    assert_eq!(answer["content"], expected);
    let id = answer["tool_calls"][0]["id"].as_str().unwrap();
    assert_eq!(id.len(), 9);
    assert_eq!(sent["messages"][2]["tool_call_id"], id);
    assert!(sent["stream_options"].is_null());
}

#[test]
fn openrouter_gets_its_thoughts_back() {
    let text = |text: &str, signature: Value| {
        json!({ "reasoning_details": [{ "type": "reasoning.text", "text": text,
            "signature": signature, "format": "anthropic-claude-v1", "index": 0 }] })
    };
    let hidden = json!({ "type": "reasoning.encrypted", "data": "abc", "id": "r1", "index": 1 });
    let sent = second_request(
        Api::OpenRouter,
        &[
            text("Hm, ", Value::Null),
            text("yes", Value::Null),
            text("", "sig".into()),
            json!({ "content": "", "reasoning_details": [hidden] }),
        ],
    );
    let whole = json!({ "type": "reasoning.text", "text": "Hm, yes", "signature": "sig",
        "format": "anthropic-claude-v1", "index": 0 });
    let answer = &sent["messages"][1];
    assert_eq!(answer["reasoning_details"], json!([whole, hidden]));
    assert_eq!(sent["reasoning"], json!({ "enabled": true }));
}

#[test]
fn openrouter_checks_the_key_before_the_list() {
    let list = json!({ "data": [{ "id": "a/b", "supported_parameters": ["tools"] }] });
    let models = |key: Reply| {
        let model = FakeModel::start(vec![key]);
        model.set_models(Reply::status(200, &list.to_string()));
        let endpoint = task(Api::OpenRouter, &model, Vec::new()).model.endpoint;
        let provider = Provider::new().unwrap();
        let models = runtime().block_on(provider.models(&endpoint));
        assert_eq!(model.requests()[0].path, "/v1/key");
        models
    };
    let known = models(Reply::status(200, r#"{"data":{}}"#)).unwrap();
    assert_eq!(known[0].id, "a/b");
    let wrong = models(Reply::status(
        401,
        r#"{"error":{"code":401,"message":"No"}}"#,
    ));
    assert_eq!(wrong, Err(Failure::KeyRejected));
}

#[test]
fn a_provider_that_breaks_midway_is_understood() {
    let broken = |code: u16, message: &str| {
        let error = json!({ "code": code, "message": message });
        let model = FakeModel::start(vec![Reply::broken_by(&error)]);
        let task = task(Api::OpenRouter, &model, vec![ChatMessage::user("Hi")]);
        play(&task, &Person::default()).unwrap_err()
    };
    let broke = "Insufficient credits";
    assert_eq!(broken(402, broke), Failure::Refused(broke.into()));
}
