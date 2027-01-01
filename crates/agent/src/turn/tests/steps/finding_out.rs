use crate::turn::tests::*;

#[test]
fn it_looks_back_once_before_it_ends() {
    let folder = project("turn-looks-back");
    let write = |path: &str| ("write_file", json!({ "path": path, "content": "1" }));
    let person = Person::who_says(&[AskReply::AllowInSession]);
    let (result, model) = work(
        &folder,
        vec![
            Reply::calls(&[], &[write("a.js"), write("b.js")]),
            Reply::answer(&["Both are written."]),
            Reply::calls(&[], &[read("a.js")]),
            Reply::answer(&["They work."]),
        ],
        &person,
    );
    assert_eq!(result.unwrap().said, "They work.");
    let sent = body(&model, 2)["messages"].as_array().unwrap().clone();
    let last = sent.last().unwrap()["content"].as_str().unwrap();
    assert!(last.starts_with("[The app looked back") && last.contains("a.js, b.js"));
    assert_eq!(model.requests().len(), 4);
}

#[test]
fn it_finds_the_answer_by_itself() {
    let folder = project("turn-finds");
    let steps = json!({ "tasks": [{ "label": "Look", "state": "active" }] });
    let person = Person::default();
    let (result, model) = work(
        &folder,
        vec![
            Reply::calls(
                &["Let me look."],
                &[
                    ("update_tasks", steps),
                    ("search", json!({ "pattern": "settings" })),
                ],
            ),
            Reply::calls(&[], &[read("src/settings.rs")]),
            Reply::answer(&["In settings.toml."]),
        ],
        &person,
    );
    assert_eq!(result.unwrap().halt, None);
    let expected = [
        (ToolKind::Search, "settings".to_owned(), ToolStatus::Passed),
        (
            ToolKind::Read,
            "src/settings.rs".to_owned(),
            ToolStatus::Passed,
        ),
    ];
    assert_eq!(person.tools(), expected);
    assert!(person.seen().iter().any(|progress| matches!(
        progress,
        Progress::Tasks(tasks) if tasks[0].state == TaskState::Active
    )));
    assert!(person.asked.lock().unwrap().is_empty());

    let last = body(&model, 2);
    let sent = last["messages"].as_array().unwrap();
    assert_eq!(sent[1]["tool_calls"].as_array().unwrap().len(), 2);
    assert!(
        sent[3]["content"]
            .as_str()
            .unwrap()
            .contains("src/settings.rs\n1:")
    );
    assert_eq!(sent[5]["tool_call_id"], "read_file-0");
    assert!(
        sent[5]["content"]
            .as_str()
            .unwrap()
            .contains("settings.toml")
    );
    assert_eq!(last["tools"].as_array().unwrap().len(), 13);
}

#[test]
fn it_asks_before_it_looks_outside() {
    let folder = project("turn-outside");
    let person = Person::who_says(&[
        AskReply::Deny {
            why: Some("not yours".into()),
        },
        AskReply::AllowInSession,
        AskReply::AllowOnce,
    ]);
    let outside = "../other/notes.txt";
    let (result, model) = work(
        &folder,
        vec![
            Reply::calls(&[], &[read(outside)]),
            Reply::calls(&[], &[read(outside), read(outside)]),
            Reply::calls(&[], &[read(".env")]),
            Reply::answer(&["Done"]),
        ],
        &person,
    );
    assert!(result.is_ok());
    let concerns: Vec<Concern> = person
        .asked
        .lock()
        .unwrap()
        .iter()
        .map(|about| match about {
            AskAbout::Permission(permission) => permission.concern,
            other => panic!("not a permission: {other:?}"),
        })
        .collect();
    let outside = Concern::OutsideFolder;
    assert_eq!(concerns, [outside, outside, Concern::MayHoldSecrets]);
    let last = body(&model, 3)["messages"].as_array().unwrap().clone();
    let content = |i: usize| last[i]["content"].as_str().unwrap().to_owned();
    assert!(content(2).contains("said: not yours") && !content(2).contains("outside"));
    assert!(content(4).contains("outside") && content(5).contains("outside"));
    assert!(content(7).contains("hunter2"));
}

#[test]
fn a_question_goes_to_the_user() {
    let folder = project("turn-question");
    let person = Person::who_says(&[AskReply::Answer("Blue".into())]);
    let question = json!({ "question": "Which one?", "options": ["Red", "Blue", "Red"] });
    let (_, model) = work(
        &folder,
        vec![
            Reply::calls(&[], &[("ask_user", question)]),
            Reply::answer(&["Blue it is"]),
        ],
        &person,
    );
    let asked = AskAbout::Question(common::Question {
        text: "Which one?".into(),
        options: vec!["Red".into(), "Blue".into()],
    });
    assert_eq!(person.asked.lock().unwrap()[..], [asked]);
    let last = body(&model, 1);
    assert_eq!(last["messages"][2]["content"], "The user answered: Blue");
}

#[test]
fn it_stops_when_it_goes_in_circles() {
    let folder = project("turn-circles");
    let same = || Reply::calls(&[], &[read("src/settings.rs")]);
    let person = Person::default();
    let (result, model) = work(&folder, vec![same(), same(), same(), same()], &person);
    assert_eq!(result.unwrap().halt, Some(Halt::Repeating));
    assert_eq!(model.requests().len(), 3);

    let wrong = |i: usize| Reply::calls(&[], &[("fly", json!({ "to": i }))]);
    let (result, model) = work(&folder, (0..9).map(wrong).collect(), &Person::default());
    assert_eq!(result.unwrap().halt, Some(Halt::Confused));
    assert_eq!(model.requests().len(), 4);
}

#[test]
fn a_skill_is_opened_when_the_model_asks_for_it() {
    let folder = project("turn-skill");
    folder.write(
        "app/.claude/skills/release/SKILL.md",
        "---\ndescription: Ships a version\n---\nTag version $0.",
    );
    let use_skill = |name: &str| {
        let input = json!({ "name": name, "arguments": "1.2" });
        Reply::calls(&[], &[("use_skill", input)])
    };
    let replies = vec![
        use_skill("release"),
        use_skill("gone"),
        use_skill("studio"),
        Reply::answer(&["Ok"]),
    ];
    let model = FakeModel::start(replies);
    let boundary = Boundary::new(&folder.path().join("app")).unwrap();
    let skills = Arc::new(Skills::find(Some(&boundary), None));
    let mut task = task(
        Api::ChatCompletions,
        &model,
        vec![ChatMessage::user("Ship it")],
    );
    task.tools = Some(Toolbox::new(boundary, skills, Kit::default(), 1));
    let person = Person::default();
    assert_eq!(play(&task, &person).unwrap().halt, None);
    assert!(body(&model, 0)["tools"].to_string().contains("use_skill"));
    let said = body(&model, 3)["messages"].to_string();
    assert!(said.contains("Tag version 1.2."));
    assert!(said.contains("There is no skill named gone."));
    assert!(
        said.contains("You work in Ferris Studio now.") && said.contains("What to design: 1.2")
    );
}
