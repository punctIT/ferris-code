mod claude;
mod openai;

use common::Effort;

use crate::provider::Thought;
use crate::turn::tests::*;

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
