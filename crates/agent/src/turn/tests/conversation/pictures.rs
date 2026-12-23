use base64::Engine;
use base64::engine::general_purpose::STANDARD;

use crate::fake::picture;
use crate::pictures::Album;
use crate::turn::tests::*;

const TEXT: &str = "What is wrong?\n[Picture: shot.png]";

fn showing(api: Api, model: &FakeModel, folder: &TestFolder, sight: Sight) -> Task {
    let album = Album::new(Some(folder.path().join("pictures")), 1);
    let shot = album.keep("shot.png", &picture(30, 20)).unwrap();
    let asked = ChatMessage::user("What is wrong?").with_pictures(vec![shot]);
    let mut task = task(api, model, vec![asked]);
    task.model.sight = sight;
    task.album = album.into();
    task
}

fn answered(api: Api, sight: Sight) -> Value {
    let folder = TestFolder::new(&format!("shown-{api:?}-{sight:?}"));
    let answer = json!({ "type": "text", "text": "The colour" });
    let said = json!({ "type": "output_text", "text": "The colour", "annotations": [] });
    let item = json!({ "type": "message", "role": "assistant", "content": [said] });
    let model = FakeModel::start(vec![match api {
        Api::Claude => Reply::claude(&[answer], "end_turn"),
        Api::Responses => Reply::responses(&[item]),
        _ => Reply::answer(&["The colour"]),
    }]);
    let task = showing(api, &model, &folder, sight);
    let outcome = play(&task, &Person::default()).unwrap();
    assert_eq!(outcome.said, "The colour");
    body(&model, 0)
}

#[test]
fn every_kind_of_provider_gets_the_picture() {
    let data = STANDARD.encode(picture(30, 20));
    let address = format!("data:image/png;base64,{data}");
    let usual = json!([
        { "type": "text", "text": TEXT },
        { "type": "image_url", "image_url": { "url": address } },
    ]);
    for api in [
        Api::ChatCompletions,
        Api::Groq,
        Api::Gemini,
        Api::Mistral,
        Api::DeepSeek,
        Api::OpenRouter,
    ] {
        let sent = answered(api, Sight::Yes);
        assert_eq!(sent["messages"][0]["content"], usual, "{api:?}");
    }
    let sent = answered(Api::Responses, Sight::Yes);
    let expected = json!([
        { "type": "input_text", "text": TEXT },
        { "type": "input_image", "image_url": address },
    ]);
    assert_eq!(sent["input"][0]["content"], expected);
    let sent = answered(Api::Claude, Sight::Yes);
    let source = json!({ "type": "base64", "media_type": "image/png", "data": data });
    let expected = json!([
        { "type": "text", "text": TEXT },
        { "type": "image", "source": source },
    ]);
    assert_eq!(sent["messages"][0]["content"], expected);
}

#[test]
fn a_model_that_cant_see_is_told_about_the_picture() {
    let sent = answered(Api::Groq, Sight::No);
    let content = sent["messages"][0]["content"].as_str().unwrap();
    assert!(content.contains("shot.png") && content.contains("can't see pictures"));
}

#[test]
fn a_model_that_turns_out_not_to_see_is_asked_again_without_the_picture() {
    let folder = TestFolder::new("shown-again");
    let refusal = json!({ "error": { "message": "image input is not supported" } });
    let model = FakeModel::start(vec![
        Reply::status(500, &refusal.to_string()),
        Reply::answer(&["I can't see it"]),
    ]);
    let task = showing(Api::ChatCompletions, &model, &folder, Sight::Unknown);
    let outcome = play(&task, &Person::default()).unwrap();
    assert_eq!(outcome.said, "I can't see it");
    assert!(body(&model, 0)["messages"][0]["content"].is_array());
    assert!(body(&model, 1)["messages"][0]["content"].is_string());
}

#[test]
fn the_agent_sees_the_pictures_it_opens() {
    let folder = project("shown-by-tool");
    std::fs::write(folder.path().join("app/logo.png"), picture(16, 16)).unwrap();
    let model = FakeModel::start(vec![
        Reply::calls(&[], &[read("logo.png"), read("src/settings.rs")]),
        Reply::answer(&["Orange"]),
    ]);
    let history = vec![ChatMessage::user("Which colour is the logo?")];
    let mut task = with_tools(task(Api::ChatCompletions, &model, history), &folder);
    let album = Arc::new(Album::new(Some(folder.path().join("pictures")), 1));
    task.album = album.clone();
    task.tools.as_mut().unwrap().kit.album = album;
    let person = Person::default();
    play(&task, &person).unwrap();

    let sent = body(&model, 1);
    let messages = sent["messages"].as_array().unwrap();
    let roles: Vec<&str> = messages
        .iter()
        .map(|m| m["role"].as_str().unwrap())
        .collect();
    assert_eq!(roles, ["user", "assistant", "tool", "tool", "user"]);
    assert_eq!(messages[2]["content"], "[Picture: logo.png]");
    assert_eq!(messages[4]["content"][1]["type"], "image_url");
    let shown = person.seen().iter().any(|progress| match progress {
        Progress::ToolChanged(call) => {
            matches!(&call.output, ToolOutput::Picture(p) if p.width == 16)
        }
        _ => false,
    });
    assert!(shown);
}
