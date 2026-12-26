use crate::turn::tests::*;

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
    let system = json!({ "role": "developer", "content": "Be brief." });
    assert_eq!(first["input"][0], system);
    assert_eq!(first["tools"][0]["strict"], false);
    assert!(first["tools"][0]["name"].is_string());
    let second = body(&model, 1);
    let input = second["input"].as_array().unwrap();
    assert_eq!(input[2..4], [thought, call]);
    assert_eq!(input[4]["call_id"], "c1");
    let output = input[4]["output"].as_str().unwrap();
    assert!(output.contains("settings.toml"));
    assert_eq!(first["prompt_cache_key"], second["prompt_cache_key"]);
    assert_eq!(first["tools"], second["tools"]);
    assert_eq!(first["input"].as_array().unwrap()[..], input[..2]);
}

#[test]
fn a_site_that_takes_no_mark_is_asked_without_it() {
    let part = json!({ "type": "output_text", "text": "Yes" });
    let answer = json!({ "type": "message", "role": "assistant", "content": [part] });
    let refusal = json!({ "error": {
        "message": "Unsupported parameter: prompt_cache_key", "code": "unsupported_parameter",
    } });
    let model = FakeModel::start(vec![
        Reply::status(400, &refusal.to_string()),
        Reply::responses(std::slice::from_ref(&answer)),
        Reply::responses(&[answer]),
    ]);
    let task = task(Api::Responses, &model, vec![ChatMessage::user("Hi")]);
    for _ in 0..2 {
        assert_eq!(play(&task, &Person::default()).unwrap().said, "Yes");
    }
    let marks = [0, 1, 2].map(|request| body(&model, request)["prompt_cache_key"].is_string());
    assert_eq!(marks, [true, false, false]);
}

#[test]
fn a_site_that_only_knows_the_mark_still_answers() {
    let part = json!({ "type": "output_text", "text": "Yes" });
    let answer = json!({ "type": "message", "role": "assistant", "content": [part] });
    let refusal = json!({ "error": { "message": "Unsupported parameter: prompt_cache_options" } });
    let model = FakeModel::start(vec![
        Reply::status(400, &refusal.to_string()),
        Reply::responses(std::slice::from_ref(&answer)),
        Reply::responses(&[answer]),
        Reply::status(400, r#"{ "error": { "message": "Something else" } }"#),
    ]);
    let mut task = task(Api::Responses, &model, vec![ChatMessage::user("Hi")]);
    task.model.name = "gpt-5.6-luna".into();
    for _ in 0..2 {
        assert_eq!(play(&task, &Person::default()).unwrap().said, "Yes");
    }
    assert!(play(&task, &Person::default()).is_err());
    let asked = |request: usize| body(&model, request);
    let options = [0, 1, 2].map(|request| asked(request)["prompt_cache_options"].is_object());
    assert_eq!(options, [true, false, false]);
    assert!(asked(2)["prompt_cache_key"].is_string());
    assert_eq!(model.requests().len(), 4);
}
