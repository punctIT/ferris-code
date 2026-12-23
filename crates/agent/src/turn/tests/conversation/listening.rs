use crate::turn::tests::*;

fn says(person: &Person, after: usize, turn: u64, text: &str) {
    let words = Words {
        turn,
        text: text.into(),
        pictures: Vec::new(),
    };
    person.says.lock().unwrap().push_back((after, words));
}

fn last_asked(model: &FakeModel, request: usize) -> String {
    let body = body(model, request);
    let last = body["messages"].as_array().unwrap().last().unwrap().clone();
    assert_eq!(last["role"], "user");
    last["content"].as_str().unwrap().to_owned()
}

#[test]
fn it_hears_the_user_between_two_steps() {
    let folder = project("listen-steps");
    let person = Person::who_says(&[AskReply::AllowOnce]);
    says(&person, 1, 5, "Call it notes.txt instead");
    let write = json!({ "path": "notes.txt", "content": "hello\n" });
    let model = FakeModel::start(vec![
        Reply::calls(&[], &[read("src/settings.rs")]),
        Reply::calls(&[], &[("write_file", write)]),
        Reply::answer(&["Done"]),
    ]);
    let history = vec![ChatMessage::user("Look")];
    let task = with_tools(task(Api::ChatCompletions, &model, history), &folder);
    assert_eq!(play(&task, &person).unwrap().said, "Done");
    let asked = last_asked(&model, 1);
    assert!(asked.contains("while you were working"));
    assert!(asked.ends_with("Call it notes.txt instead"));
    let completed = person.seen().into_iter().find_map(|seen| match seen {
        Progress::Completed(message) => Some(message),
        _ => None,
    });
    assert_eq!(completed, Some(ChatMessage::user(asked)));
    let journal = &task.tools.as_ref().unwrap().kit.journal;
    assert_eq!(journal.turns(), [(5, 1)]);
}

#[test]
fn an_agent_can_be_named_while_it_works() {
    let folder = project("listen-agents");
    let person = Person::default();
    says(&person, 1, 2, "Send @explore too");
    let model = FakeModel::start(vec![
        Reply::calls(&[], &[read("src/settings.rs")]),
        Reply::answer(&["Fine"]),
    ]);
    let history = vec![ChatMessage::user("Look")];
    let mut task = with_tools(task(Api::ChatCompletions, &model, history), &folder);
    let crew = crate::subagent::Crew::new(None, None, crate::subagent::OwnAgents::default());
    task.tools = task.tools.map(|tools| tools.leading(crew));
    play(&task, &person).unwrap();
    let asked = last_asked(&model, 1);
    assert!(asked.contains("Send @explore too") && asked.contains("spawn_agent"));
}
