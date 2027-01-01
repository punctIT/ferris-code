use crate::sessions::tests::subagents::running::*;

#[test]
fn stopping_the_answer_stops_its_agents() {
    let work = Work::new(
        "helper-stop-all",
        vec![
            send(&[
                errand("explore", "Look here"),
                errand("explore", "Look there"),
            ]),
            slowly(),
            slowly(),
        ],
    );
    work.say(PermissionMode::AskBeforeEdits);
    let mut working = 0;
    work.app.wait_for(|event| {
        if let ServerEvent::ActivityChanged {
            session,
            activity: Activity::Working,
        } = event
        {
            working += usize::from(session != work.session);
        }
        (working == 2).then_some(())
    });
    work.app.ask(ClientRequest::Interrupt(work.session));
    work.is_now(work.session, Activity::Idle);
    let states = cards(&work.app.messages(work.session));
    let states: Vec<SubagentState> = states.iter().map(|card| card.state).collect();
    assert_eq!(states, [SubagentState::Stopped; 2]);
    let end = Instant::now() + PATIENCE;
    while work.model.hung_up() < 2 {
        assert!(Instant::now() < end, "an agent still listens");
        thread::sleep(Duration::from_millis(5));
    }
    assert_eq!(work.model.requests().len(), 3);

    work.model.reply(Reply::answer(&["Again"]));
    work.say(PermissionMode::AskBeforeEdits);
    work.is_now(work.session, Activity::Done);
    let body = &work.model.requests()[3].body;
    assert_eq!(body.matches("stopped this before it finished").count(), 2);
    work.app.quit();
}

#[test]
fn one_agent_can_be_stopped_alone() {
    let work = Work::new(
        "helper-stop-one",
        vec![
            send(&[
                errand("explore", "Look here"),
                errand("explore", "Look there"),
            ]),
            Reply::answer(&["One of them"]),
        ],
    );
    work.model.reply_to(&asked_to("Look here"), slowly());
    work.model.reply_to(&asked_to("Look there"), done_in(100));
    work.say(PermissionMode::AskBeforeEdits);
    let helper = work.helper().id;
    work.is_now(helper, Activity::Working);
    work.app.ask(ClientRequest::Interrupt(helper));
    work.is_now(work.session, Activity::Done);
    let cards = cards(&work.app.messages(work.session));
    assert_eq!(cards[0].state, SubagentState::Stopped);
    assert_eq!(cards[1].state, SubagentState::Done);
    let last = &work.model.requests()[3].body;
    assert!(last.contains("The user stopped this agent"));
    work.app.quit();
}

#[test]
fn a_second_agent_joins_the_first_after_send_now() {
    let work = Work::new(
        "helper-joins",
        vec![
            send(&[errand("general", "Do X"), errand("explore", "Look")]),
            send(&[errand("general", "Do Y")]),
            Reply::answer(&["All three are done"]),
        ],
    );
    work.model.reply_to(&asked_to("Do X"), done_in(250));
    work.model.reply_to(&asked_to("Look"), done_in(0));
    work.model.reply_to(&asked_to("Do Y"), done_in(50));
    work.say(PermissionMode::AskBeforeEdits);
    let first = work.helper().id;
    work.is_now(first, Activity::Working);
    let session = work.session;
    work.app.say(session, "Start another one that does Y");
    let message = work.app.wait_for(|event| match event {
        ServerEvent::WaitingChanged { waiting, .. } => waiting.first().map(|w| w.id),
        _ => None,
    });
    work.app
        .ask(ClientRequest::SendWaiting { session, message });
    let mut over = Vec::new();
    work.app.wait_for(|event| {
        if let ServerEvent::BlockUpdated {
            block: Block::Agent(agent),
            ..
        } = &event
            && agent.state.is_over()
            && agent.title != "Look"
        {
            over.push((agent.title.clone(), agent.state));
        }
        let done = ServerEvent::ActivityChanged {
            session,
            activity: Activity::Done,
        };
        (event == done).then_some(())
    });
    let titles: Vec<&str> = over.iter().map(|(title, _)| title.as_str()).collect();
    assert_eq!(titles, ["Do Y", "Do X"]);
    assert!(over.iter().all(|(_, how)| *how == SubagentState::Done));

    let work = work.start_again();
    let messages = work.app.messages(session);
    let roles: Vec<Role> = messages.iter().map(|(role, _)| *role).collect();
    let both = [Role::User, Role::Assistant];
    assert_eq!(roles, [both, both].concat());
    assert_eq!(cards(&messages[..2]).len(), 2);
    let cards = cards(&messages);
    let states: Vec<_> = cards.iter().map(|c| (c.title.as_str(), c.state)).collect();
    let done = SubagentState::Done;
    assert_eq!(states, [("Do X", done), ("Look", done), ("Do Y", done)]);
    assert_eq!(work.model.requests().len(), 6);
    work.app.quit();
}

#[test]
fn a_stop_is_remembered_when_agents_were_away() {
    let work = Work::new(
        "helper-stop-away",
        vec![
            send(&[errand("explore", "Look")]),
            Reply::answer(&["It looks"]),
        ],
    );
    work.model.reply_to(&asked_to("Look"), slowly());
    work.say(PermissionMode::AskBeforeEdits);
    let helper = work.helper().id;
    work.is_now(helper, Activity::Working);
    while work.model.requests().len() < 3 {
        thread::sleep(Duration::from_millis(5));
    }
    thread::sleep(Duration::from_millis(150));
    let work = work.start_again();
    work.model.reply(Reply::answer(&["Again"]));
    work.say(PermissionMode::AskBeforeEdits);
    work.is_now(work.session, Activity::Done);
    let messages = work.app.messages(work.session);
    assert_eq!(cards(&messages)[0].state, SubagentState::Stopped);
    let requests = work.model.requests();
    let last = &requests.last().unwrap().body;
    assert_eq!(last.matches("They won't report").count(), 1);
    work.app.quit();
}

#[test]
fn agents_are_deleted_together_with_their_session() {
    let work = Work::new(
        "helper-delete",
        vec![
            send(&[
                errand("explore", "Look here"),
                errand("explore", "Look there"),
            ]),
            slowly(),
            slowly(),
        ],
    );
    work.say(PermissionMode::AskBeforeEdits);
    let helper = work.helper().id;
    work.is_now(helper, Activity::Working);
    assert_eq!(work.files(), 3);
    work.app.ask(ClientRequest::DeleteSession(work.session));
    let mut deleted = Vec::new();
    work.app.wait_for(|event| {
        if let ServerEvent::SessionDeleted(id) = event {
            deleted.push(id);
        }
        deleted.contains(&work.session).then_some(())
    });
    assert_eq!(deleted.len(), 3);
    assert_eq!(work.files(), 0);
    work.app.quit();
}
