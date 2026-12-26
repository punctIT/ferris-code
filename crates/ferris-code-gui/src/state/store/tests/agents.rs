use super::*;

#[test]
fn an_agent_is_neither_listed_nor_announced() {
    let mut store = Store::default();
    let mut agent = summary(2);
    agent.parent = Some(SessionId(1));
    store.sessions = vec![summary(1), agent];
    let listed: Vec<SessionId> = store.sessions_of(SessionKind::Code).map(|s| s.id).collect();
    assert_eq!(listed, [SessionId(1)]);
    for (id, announced) in [(1, true), (2, false)] {
        let asks = ServerEvent::ActivityChanged {
            session: SessionId(id),
            activity: Activity::NeedsInput,
        };
        let applied = store.apply(asks, 0.0);
        assert_eq!(matches!(applied, Applied::AnswerNeeded(_)), announced);
    }
}

#[test]
fn the_conversation_of_an_agent_is_open_next_to_the_main_one() {
    let mut store = Store::default();
    opened(&mut store, vec![]);
    let mut agent = summary(5);
    agent.parent = Some(SessionId(1));
    store.sessions.push(agent.clone());
    let event = ServerEvent::SessionOpened {
        summary: agent,
        messages: vec![],
        earlier: Box::default(),
        details: SessionDetails::default(),
        team: Box::default(),
        asks: vec![],
        waiting: vec![],
        busy: BusyFor::default(),
    };
    store.apply(event, 0.0);
    assert_eq!(store.open_id(), Some(SessionId(1)));
    for session in [1, 5] {
        let message = Message {
            id: MessageId(session),
            role: Role::Assistant,
            blocks: vec![],
        };
        let session = SessionId(session);
        store.apply(ServerEvent::MessageStarted { session, message }, 0.0);
    }
    let talk = store.agent.as_ref().unwrap();
    assert_eq!((talk.summary.id, talk.messages.len()), (SessionId(5), 1));
    assert_eq!(store.open.as_ref().unwrap().messages.len(), 1);
    store.apply(ServerEvent::SessionDeleted(SessionId(5)), 0.0);
    assert!(store.agent.is_none() && store.open.is_some());
}

#[test]
fn agents_at_work_come_first_then_the_newest() {
    let agent = |id, state| {
        Block::Agent(Subagent {
            session: SessionId(id),
            kind: SubagentKind::Explore,
            title: "Look".into(),
            model: None,
            state,
            doing: None,
            steps: 0,
            seconds: 0,
        })
    };
    let (done, going) = (SubagentState::Done, SubagentState::Working);
    let answer = |id, blocks| Message {
        id: MessageId(id),
        role: Role::Assistant,
        blocks,
    };
    let mut store = Store::default();
    opened(&mut store, vec![]);
    let open = store.open.as_mut().unwrap();
    open.messages = vec![
        answer(1, vec![agent(2, done), agent(3, done)]),
        answer(4, vec![agent(5, done), agent(6, going), agent(7, going)]),
    ];
    let order: Vec<u64> = open.agents().iter().map(|agent| agent.session.0).collect();
    assert_eq!(order, [6, 7, 5, 3, 2]);
    assert_eq!(open.agent(SessionId(3)).unwrap().state, done);
    assert_eq!(open.agent(SessionId(9)), None);
}

#[test]
fn letters_stay_with_the_chat_of_their_team() {
    let mut store = Store::default();
    opened(&mut store, vec![]);
    let written = |session| ServerEvent::LetterWritten {
        session: SessionId(session),
        letter: Letter {
            from: Correspondent::Agent("Test it".into()),
            to: Correspondent::Agent("Write it".into()),
            text: format!("From chat {session}"),
        },
    };
    store.apply(written(2), 0.0);
    store.apply(written(1), 0.0);
    let letters = &store.open.as_ref().unwrap().team.letters;
    assert_eq!(letters.len(), 1);
    assert_eq!(letters[0].text, "From chat 1");
    assert!(store.opened(SessionId(1)).is_some());
    assert!(store.opened(SessionId(2)).is_none());
}

#[test]
fn a_plan_is_shown_when_it_asks_for_a_yes() {
    let plan = |status| {
        Block::Tool(ToolCall {
            kind: ToolKind::Plan,
            target: "Go back".into(),
            status,
            note: None,
            output: ToolOutput::Markdown("# Go back".into()),
        })
    };
    let messages = vec![Message {
        id: MessageId(7),
        role: Role::Assistant,
        blocks: vec![
            plan(ToolStatus::Denied),
            Block::Text("Smaller, then.".into()),
            plan(ToolStatus::Waiting),
        ],
    }];
    let ask = Ask {
        id: AskId(1),
        about: AskAbout::Plan,
        from: None,
    };
    let session = SessionId(1);
    let shown = |applied: Applied| match applied {
        Applied::PlanProposed { session: s, plan } if s == session => Some(plan),
        _ => None,
    };
    let newest = PlanId {
        message: MessageId(7),
        block: 2,
    };
    let mut store = Store::default();
    let mut open = |asks| {
        let event = ServerEvent::SessionOpened {
            summary: summary(1),
            messages: messages.clone(),
            earlier: Box::default(),
            details: SessionDetails::default(),
            team: Box::default(),
            asks,
            waiting: vec![],
            busy: BusyFor::default(),
        };
        shown(store.apply(event, 0.0))
    };
    assert_eq!(open(vec![ask.clone()]), Some(newest));
    assert_eq!(open(vec![]), None);
    let asked = ServerEvent::AskOpened { session, ask };
    assert_eq!(shown(store.apply(asked, 0.0)), Some(newest));
    let open = store.open.as_ref().unwrap();
    let listed: Vec<usize> = open.plans().iter().map(|plan| plan.id.block).collect();
    assert_eq!(listed, [2, 0]);
    assert_eq!(open.plan(newest).unwrap().text, "# Go back");
}
