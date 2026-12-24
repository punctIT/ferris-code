use base64::Engine;
use base64::engine::general_purpose::STANDARD;

use crate::fake::picture;
use crate::pictures::Album;
use crate::turn::tests::*;

fn made(width: u32) -> Reply {
    let data = STANDARD.encode(picture(width, 20));
    let usage = json!({ "input_tokens": 12, "output_tokens": 300 });
    let body = json!({ "data": [{ "b64_json": data }], "usage": usage });
    Reply::status(200, &body.to_string())
}

fn with_album(mut task: Task, folder: &TestFolder) -> Task {
    task.album = Album::new(Some(folder.path().to_owned()), 1).into();
    task
}

fn with_painter(mut task: Task) -> Task {
    task.painter = Some(Painter {
        endpoint: task.model.endpoint.clone(),
        name: "some/image-2".into(),
    });
    task
}

fn drawn(task: &Task, person: &Person) -> Result<Outcome, Failure> {
    let provider = Provider::new().unwrap();
    runtime().block_on(draw(&provider, task, FAST, person))
}

fn said(person: &Person) -> Vec<ChatMessage> {
    let seen = person.seen().into_iter();
    let said = seen.filter_map(|progress| match progress {
        Progress::Said(message) => Some(message),
        _ => None,
    });
    said.collect()
}

#[test]
fn a_picture_model_answers_with_a_picture_and_can_change_it() {
    let folder = TestFolder::new("draw-alone");
    let model = FakeModel::start(vec![made(30), made(31)]);
    let first = vec![ChatMessage::user("A crab on the beach")];
    let mut task = with_album(task(Api::Responses, &model, first), &folder);
    let person = Person::default();
    drawn(&task, &person).unwrap();
    let shown = |person: &Person| {
        let mut seen = person.seen().into_iter();
        let picture = seen.find_map(|progress| match progress {
            Progress::Picture(picture) => Some(picture),
            _ => None,
        });
        picture.unwrap()
    };
    assert_eq!(shown(&person).name, "A crab on the beach");
    assert_eq!(model.requests()[0].path, "/v1/images/generations");
    assert_eq!(body(&model, 0)["prompt"], "A crab on the beach");

    task.history.extend(said(&person));
    task.history.push(ChatMessage::user("Make it blue"));
    let person = Person::default();
    drawn(&task, &person).unwrap();
    assert_eq!(shown(&person).width, 31);
    assert_eq!(model.requests()[1].path, "/v1/images/edits");
    let sent = body(&model, 1)["images"][0]["image_url"].clone();
    let before = STANDARD.encode(picture(30, 20));
    assert_eq!(sent, format!("data:image/png;base64,{before}"));

    task.history.extend(said(&person));
    task.history.push(ChatMessage::user("What is it?"));
    task.model.endpoint.api = Api::OpenRouter;
    model.reply(Reply::answer(&["A crab"]));
    assert_eq!(play(&task, &Person::default()).unwrap().said, "A crab");
    let sent = body(&model, 2);
    assert!(!sent.to_string().contains("tool_call"));
    assert_eq!(sent["messages"].as_array().unwrap().len(), 5);
}

#[test]
fn a_model_that_writes_asks_another_one_for_the_picture() {
    let folder = TestFolder::new("draw-asked");
    let wish = json!({ "prompt": "A crab\nwith a hat" });
    let change = json!({ "prompt": "A red hat", "change_last": true });
    let model = FakeModel::start(vec![
        Reply::calls(&[], &[("make_picture", wish)]),
        made(30),
        Reply::calls(&[], &[("make_picture", change)]),
        made(31),
        Reply::answer(&["Do you like it?"]),
    ]);
    let asked = vec![ChatMessage::user("Draw a crab")];
    let task = with_painter(task(Api::OpenRouter, &model, asked));
    let person = Person::default();
    let outcome = play(&with_album(task, &folder), &person).unwrap();
    assert_eq!(outcome.said, "Do you like it?");
    let shown = |target: &str| (ToolKind::Draw, target.to_owned(), ToolStatus::Passed);
    assert_eq!(
        person.tools(),
        [shown("A crab with a hat"), shown("A red hat")]
    );

    let first = body(&model, 0);
    assert_eq!(first["tools"].as_array().unwrap().len(), 1);
    assert_eq!(model.requests()[1].path, "/v1/images");
    assert_eq!(body(&model, 1)["model"], "some/image-2");
    assert!(body(&model, 1)["input_references"].is_null());
    let sent = body(&model, 3)["input_references"].clone();
    assert_eq!(sent.as_array().unwrap().len(), 1);
}

#[test]
fn a_picture_that_cant_be_made_is_explained_to_the_model() {
    let refusal = json!({ "error": { "message": "It shows a real person." } });
    let wish = |change: bool| json!({ "prompt": "A singer", "change_last": change });
    let model = FakeModel::start(vec![
        Reply::calls(&[], &[("make_picture", wish(true))]),
        Reply::calls(&[], &[("make_picture", wish(false))]),
        Reply::status(400, &refusal.to_string()),
        Reply::answer(&["I can't draw that"]),
    ]);
    let asked = vec![ChatMessage::user("Draw a singer")];
    let task = with_painter(task(Api::OpenRouter, &model, asked));
    let person = Person::default();
    play(&task, &person).unwrap();
    let results = said(&person).into_iter();
    let results = results.filter(|m| matches!(m, ChatMessage::Tool { failed: true, .. }));
    let results: Vec<String> = results.map(|m| m.content().to_owned()).collect();
    assert!(results[0].contains("no picture in this conversation"));
    assert_eq!(results[1], "No picture was made. It shows a real person.");
    assert_eq!(person.tools().len(), 1);
}
