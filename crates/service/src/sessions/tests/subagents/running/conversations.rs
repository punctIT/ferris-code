use crate::sessions::tests::subagents::running::*;

#[test]
fn an_agent_has_its_own_conversation_even_after_a_restart() {
    let work = Work::new(
        "helper-talk",
        vec![
            send(&[errand("explore", "Read the file")]),
            Reply::answer(&["It reads"]),
            Reply::answer(&["One"]),
        ],
    );
    let its = asked_to("Read the file");
    work.model.reply_to(&its, read("a.txt"));
    work.model.reply_to(&its, Reply::answer(&["It says one"]));
    work.say(PermissionMode::AskBeforeEdits);
    let helper = work.helper();
    assert_eq!(helper.parent, Some(work.session));
    assert_eq!(helper.title, "Read the file");
    work.is_now(work.session, Activity::Done);

    let work = work.start_again();
    let messages = work.app.messages(work.session);
    let [card] = &cards(&messages)[..] else {
        panic!("one card");
    };
    assert_eq!(
        (card.session, card.kind.clone()),
        (helper.id, SubagentKind::Explore)
    );
    assert_eq!((card.state, card.steps), (SubagentState::Done, 1));
    assert_eq!(card.doing, None);
    let talk = work.app.messages(helper.id);
    assert_eq!(talk[0], user("Read the file, please"));
    assert_eq!(tools(&talk), [("a.txt".into(), ToolStatus::Passed)]);
    assert_eq!(talk[1].1.last(), Some(&Block::Text("It says one".into())));
    let requests = (work.requests_of(work.session), work.requests_of(helper.id));
    assert_eq!(requests, (5, 2));

    let now = "And now?";
    work.model.reply_to(now, Reply::answer(&["Still one"]));
    work.app.say(helper.id, now);
    work.is_now(work.session, Activity::Done);
    let talk = work.app.messages(helper.id);
    assert_eq!(talk[2..], [user(now), assistant("Still one")]);
    assert_eq!(work.model.requests().len(), 6);
    work.app.quit();
}

#[test]
fn an_agent_from_a_file_can_be_asked_for_by_its_name() {
    let work = Work::new(
        "helper-own",
        vec![
            send(&[errand("reviewer", "Review the file")]),
            Reply::answer(&["It reviews"]),
            Reply::answer(&["Fine"]),
        ],
    );
    let its = asked_to("Review the file");
    work.model.reply_to(&its, Reply::answer(&["It is short"]));
    work.folder.write(
        "app/.claude/agents/reviewer.md",
        "---\ndescription: Reviews files\ntools: Read\nmodel: haiku\n---\nBe strict.",
    );
    let folder = work.folder.path().join("app").display().to_string();
    work.app.ask(ClientRequest::ReadPrompts(Some(folder)));
    let known = work.app.wait_for(|event| match event {
        ServerEvent::PromptsRead { prompts, .. } => Some(prompts.agents),
        _ => None,
    });
    let names: Vec<&str> = known.iter().map(|agent| agent.kind.name()).collect();
    assert_eq!(names, ["explore", "general", "reviewer"]);
    assert_eq!(known[2].model.as_deref(), Some("haiku"));

    work.app.say(work.session, "Ask @reviewer about a.txt");
    work.is_now(work.session, Activity::Done);
    let messages = work.app.messages(work.session);
    assert_eq!(messages[0], user("Ask @reviewer about a.txt"));
    let cards = cards(&messages);
    assert_eq!(cards[0].kind, SubagentKind::Own("reviewer".into()));
    assert_eq!(
        (cards[0].state, &cards[0].model),
        (SubagentState::Done, &None)
    );
    let requests = work.model.requests();
    assert!(requests[0].body.contains("- reviewer: Reviews files"));
    assert!(requests[0].body.contains("asks for the agent reviewer"));
    let its = requests.iter().find(|asked| asked.body.contains(&its));
    let its = &its.unwrap().body;
    assert!(its.contains("Be strict.") && !its.contains("edit_file"));
    work.app.quit();
}

#[test]
fn a_question_of_an_agent_can_be_answered_from_both_conversations() {
    for from_the_agent in [false, true] {
        let work = Work::new(
            if from_the_agent {
                "helper-asks-there"
            } else {
                "helper-asks-here"
            },
            vec![
                send(&[errand("general", "Write it")]),
                Reply::answer(&["It writes"]),
                Reply::answer(&["Done"]),
            ],
        );
        let its = asked_to("Write it");
        work.model.reply_to(&its, write("b.txt", "b\n"));
        work.model.reply_to(&its, Reply::answer(&["Written"]));
        work.say(PermissionMode::AskBeforeEdits);
        let helper = work.helper().id;
        let ask = work.app.wait_for_ask();
        let from = ask.from.as_ref().unwrap();
        assert_eq!((from.session, from.title.as_str()), (helper, "Write it"));
        work.is_now(work.session, Activity::NeedsInput);
        for session in [work.session, helper] {
            work.app.ask(ClientRequest::OpenSession(session));
            let asks = work.app.wait_for(|event| match event {
                ServerEvent::SessionOpened { asks, .. } => Some(asks),
                _ => None,
            });
            assert_eq!(asks, std::slice::from_ref(&ask));
        }
        work.app.ask(ClientRequest::Reply {
            session: if from_the_agent { helper } else { work.session },
            ask: ask.id,
            reply: AskReply::AllowOnce,
        });
        let mut closed = Vec::new();
        work.app.wait_for(|event| {
            if let ServerEvent::AskClosed { session, .. } = event {
                closed.push(session);
            }
            (closed.len() == 2).then_some(())
        });
        assert_eq!(closed, [work.session, helper]);
        work.is_now(work.session, Activity::Done);
        assert_eq!(work.text("b.txt").as_deref(), Some("b\n"));
        assert_eq!(work.details().changed_by[0].message, MessageId(1));
        work.undo(MessageId(1));
        assert_eq!(work.text("b.txt"), None);
        work.app.quit();
    }
}

#[test]
fn the_wait_for_the_limit_is_shown_in_the_main_conversation() {
    let work = Work::new(
        "helper-limit",
        vec![
            send(&[errand("explore", "Look")]),
            Reply::answer(&["It looks"]),
            Reply::answer(&["Ok"]),
        ],
    );
    let full = Reply::status(429, "{}").header("retry-after: 1");
    work.model.reply_to(&asked_to("Look"), full);
    work.model.reply_to(&asked_to("Look"), done_in(0));
    work.say(PermissionMode::AskBeforeEdits);
    let helper = work.helper().id;
    let mut waited = Vec::new();
    work.app.wait_for(|event| match event {
        ServerEvent::ActivityChanged {
            session,
            activity: Activity::LimitReached { .. },
        } => {
            waited.push(session);
            (waited.len() == 2).then_some(())
        }
        _ => None,
    });
    assert_eq!(waited, [helper, work.session]);
    work.is_now(work.session, Activity::Done);
    work.app.quit();
}
