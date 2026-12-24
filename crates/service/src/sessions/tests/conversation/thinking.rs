use common::{Effort, Thoughts};
use serde_json::json;

use crate::sessions::tests::project::changing::Work;
use crate::sessions::tests::*;

fn thoughts(message: &(Role, Vec<Block>)) -> Vec<&Thoughts> {
    let blocks = message.1.iter().filter_map(|block| match block {
        Block::Thoughts(thoughts) => Some(thoughts),
        _ => None,
    });
    blocks.collect()
}

#[test]
fn thoughts_are_kept_but_never_sent_back() {
    let call = json!({ "tool_calls": [{ "index": 0, "id": "c1", "type": "function",
        "function": { "name": "read_file", "arguments": r#"{"path":"a.txt"}"# } }] });
    let work = Work::new(
        "thoughts",
        vec![
            Reply::deltas(
                &[
                    json!({ "reasoning": " I need " }),
                    json!({ "reasoning": "a.txt \n" }),
                    call,
                ],
                "tool_calls",
            ),
            Reply::deltas(
                &[
                    json!({ "reasoning": "Just one word" }),
                    json!({ "content": "It says one" }),
                ],
                "stop",
            ),
            Reply::answer(&["One"]),
        ],
    );
    work.app.say(work.session, "What does it say?");
    work.app.wait_until(Activity::Done);
    let messages = work.app.messages(work.session);
    let known = thoughts(&messages[1]);
    let texts: Vec<&str> = known.iter().map(|known| known.text.as_str()).collect();
    assert_eq!(texts, ["I need a.txt", "Just one word"]);
    assert!(known.iter().all(|known| known.seconds >= Some(1)));
    let kinds = messages[1].1.iter().map(|block| match block {
        Block::Thoughts(_) => "thoughts",
        Block::Tool(_) => "tool",
        Block::Text(_) => "text",
        _ => "other",
    });
    let kinds: Vec<&str> = kinds.collect();
    assert_eq!(kinds, ["thoughts", "tool", "thoughts", "text"]);

    work.app.say(work.session, "Shorter");
    work.app.wait_until(Activity::Done);
    let requests = work.model.requests();
    assert!(requests.iter().all(|r| !r.body.contains("I need")));
    assert!(requests.iter().all(|r| !r.body.contains("Just one word")));
    work.app.quit();
}

#[test]
fn thoughts_end_when_it_is_stopped_or_starts_over() {
    let folder = TestFolder::new("thoughts-stop");
    let thinks = |count: usize| vec![json!({ "reasoning": "hm " }); count];
    let model = FakeModel::start(vec![
        Reply::deltas(&thinks(400), "stop").slowly(Duration::from_millis(10)),
        Reply::broken(&["<think>I was wrong", " about everything"]),
        Reply::deltas(
            &[json!({ "reasoning": "again" }), json!({ "content": "Hi" })],
            "stop",
        ),
    ]);
    let app = App::start(folder.path().into(), &MemoryKeys::default());
    app.connect(&model);
    let session = app.new_session();
    app.say(session, "Think");
    app.wait_for(|event| match event {
        ServerEvent::TextDelta { .. } => Some(()),
        _ => None,
    });
    app.ask(ClientRequest::Interrupt(session));
    app.wait_until(Activity::Idle);
    let messages = app.messages(session);
    let stopped = thoughts(&messages[1]);
    assert!(stopped[0].text.starts_with("hm hm") && stopped[0].seconds.is_some());

    app.say(session, "Again");
    app.wait_until(Activity::Done);
    let messages = app.messages(session);
    let texts = thoughts(messages.last().unwrap());
    let texts: Vec<&str> = texts.iter().map(|known| known.text.as_str()).collect();
    assert_eq!(texts, ["again"]);
    app.quit();
}

#[test]
fn everyone_thinks_as_hard_as_they_were_told() {
    let send = |kind: &str| {
        let task = json!({ "kind": kind, "title": "Look", "task": "Look, please" });
        Reply::calls(&[], &[("spawn_agent", task)])
    };
    let answer = || Reply::answer(&["Ok"]);
    let work = Work::new("efforts", Vec::new());
    work.folder.write(
        "app/.claude/agents/quick.md",
        "---\ndescription: Looks fast\neffort: low\n---\n",
    );
    let elsewhere = FakeModel::start(vec![
        send("quick"),
        answer(),
        answer(),
        send("explore"),
        answer(),
        answer(),
        answer(),
        answer(),
    ]);
    let its = "\"content\":\"Look, please\"";
    elsewhere.reply_to(its, answer());
    elsewhere.reply_to(its, answer());
    elsewhere.offer(&["gpt-oss-20b"]);
    work.connect_elsewhere(&elsewhere, true);
    let say = |thinking: bool, effort: Option<Effort>| {
        let mut how = how(PermissionMode::AskBeforeEdits);
        how.choice.model = "atomic-chat/gpt-oss-20b".into();
        how.choice.thinking = thinking;
        how.choice.effort = effort;
        work.app.ask(ClientRequest::SendPrompt {
            session: work.session,
            text: "Look".into(),
            pictures: Vec::new(),
            how,
        });
        work.is_now(work.session, Activity::Done);
    };
    say(true, Some(Effort::High));
    say(true, Some(Effort::Max));
    say(true, None);
    say(false, Some(Effort::High));
    let requests = elsewhere.requests();
    let efforts = |of_agents: bool| -> Vec<Option<String>> {
        let requests = requests.iter();
        let sent = requests.filter(|asked| asked.body.contains(its) == of_agents);
        let efforts = sent.map(|asked| {
            let body: serde_json::Value = serde_json::from_str(&asked.body).unwrap();
            body["reasoning_effort"].as_str().map(str::to_owned)
        });
        efforts.collect()
    };
    let (high, low) = (Some("high".to_owned()), Some("low".to_owned()));
    assert_eq!(efforts(true), [low.clone(), high.clone()]);
    let own = [vec![high; 6], vec![None, low]].concat();
    assert_eq!(efforts(false), own);
    work.app.quit();
}
