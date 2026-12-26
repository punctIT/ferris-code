use super::*;

#[test]
fn streams_text_into_the_last_block() {
    let mut store = Store::default();
    store.apply(
        ServerEvent::SessionOpened {
            summary: summary(1),
            messages: vec![],
            earlier: Box::default(),
            details: SessionDetails::default(),
            team: Box::default(),
            asks: vec![],
            waiting: vec![],
            busy: BusyFor::default(),
        },
        0.0,
    );
    let msg = Message {
        id: MessageId(7),
        role: Role::Assistant,
        blocks: vec![],
    };
    store.apply(
        ServerEvent::MessageStarted {
            session: SessionId(1),
            message: msg,
        },
        0.0,
    );
    for t in ["Hello", ", ", "world"] {
        store.apply(
            ServerEvent::TextDelta {
                session: SessionId(1),
                message: MessageId(7),
                text: t.into(),
            },
            0.0,
        );
    }
    let open = store.open.as_ref().unwrap();
    assert_eq!(
        open.messages[0].blocks,
        vec![Block::Text("Hello, world".into())]
    );
    let thoughts = |text: &str| {
        Block::Thoughts(Thoughts {
            text: text.into(),
            seconds: None,
        })
    };
    let (session, message) = (SessionId(1), MessageId(7));
    store.apply(
        ServerEvent::BlockAdded {
            session,
            message,
            block: thoughts("First"),
        },
        0.0,
    );
    store.apply(
        ServerEvent::TextDelta {
            session,
            message,
            text: ", then".into(),
        },
        0.0,
    );
    let open = store.open.as_ref().unwrap();
    assert_eq!(open.messages[0].blocks[1], thoughts("First, then"));
}

#[test]
fn messages_wait_until_the_agent_reads_them() {
    let mut store = Store::default();
    opened(&mut store, vec![]);
    let waiting = vec![WaitingMessage {
        id: WaitingId(4),
        text: "Be brief".into(),
        pictures: Vec::new(),
        now: false,
    }];
    let session = SessionId(1);
    store.apply(ServerEvent::WaitingChanged { session, waiting }, 0.0);
    let open = store.open.as_ref().unwrap();
    assert_eq!(open.waiting(WaitingId(4)).unwrap().text, "Be brief");
    assert_eq!(open.waiting(WaitingId(5)), None);
    let waiting = vec![];
    store.apply(ServerEvent::WaitingChanged { session, waiting }, 0.0);
    assert!(store.open.as_ref().unwrap().waiting.is_empty());
}

#[test]
fn questions_come_and_go() {
    let ask = |id| Ask {
        id: AskId(id),
        about: AskAbout::Question(Question {
            text: "Which one?".into(),
            options: vec![],
        }),
        from: None,
    };
    let mut store = Store::default();
    opened(&mut store, vec![ask(1)]);
    let session = SessionId(1);
    store.apply(
        ServerEvent::AskOpened {
            session,
            ask: ask(2),
        },
        0.0,
    );
    store.apply(
        ServerEvent::AskClosed {
            session,
            ask: AskId(1),
        },
        0.0,
    );
    assert_eq!(store.open.as_ref().unwrap().asks, [ask(2)]);
    store.lose_service(1.0);
    assert!(store.open.as_ref().unwrap().asks.is_empty());
}

#[test]
fn nothing_keeps_running_after_the_service_is_lost() {
    let mut store = Store::default();
    let mut busy = summary(1);
    busy.activity = Activity::Working;
    store.sessions.push(busy.clone());
    let process = Process {
        is_awaited: true,
        id: ProcessId(5),
        command: "cargo watch".into(),
        status: common::ProcessStatus::Running,
        elapsed_secs: 10,
        output: vec![],
    };
    let opened = ServerEvent::SessionOpened {
        summary: busy,
        messages: vec![],
        earlier: Box::default(),
        details: SessionDetails {
            processes: vec![process],
            ..Default::default()
        },
        team: Box::default(),
        asks: vec![],
        waiting: vec![],
        busy: BusyFor::default(),
    };
    store.apply(opened, 1.0);
    store.lose_service(4.0);
    let open = store.open.as_ref().unwrap();
    assert!(!open.is_busy() && !store.sessions[0].activity.is_busy());
    assert_eq!(open.elapsed(&open.details.processes[0], 60.0), 13);
    assert!(!store.online());
}

#[test]
fn tracks_busy_time() {
    let mut store = Store::default();
    store.sessions.push(summary(1));
    store.apply(
        ServerEvent::SessionOpened {
            summary: summary(1),
            messages: vec![],
            earlier: Box::default(),
            details: SessionDetails::default(),
            team: Box::default(),
            asks: vec![],
            waiting: vec![],
            busy: BusyFor::default(),
        },
        0.0,
    );
    let set = |store: &mut Store, activity, now| {
        store.apply(
            ServerEvent::ActivityChanged {
                session: SessionId(1),
                activity,
            },
            now,
        );
    };
    set(&mut store, Activity::Thinking, 5.0);
    set(&mut store, Activity::Working, 9.0);
    assert_eq!(store.open.as_ref().unwrap().busy_since, Some(5.0));
    let limit = Activity::LimitReached { seconds: 30 };
    set(&mut store, limit, 10.0);
    let open = store.open.as_ref().unwrap();
    assert_eq!(open.busy_since, Some(5.0));
    assert_eq!(open.seconds_to_wait(14.5), Some(26));
    assert_eq!(open.seconds_to_wait(90.0), Some(0));
    set(&mut store, Activity::Done, 12.0);
    assert_eq!(store.open.as_ref().unwrap().busy_since, None);
    assert_eq!(store.sessions[0].activity, Activity::Done);
}

#[test]
fn coming_back_to_a_session_keeps_its_time() {
    let mut store = Store::default();
    let mut busy = summary(1);
    busy.activity = Activity::LimitReached { seconds: 30 };
    let event = ServerEvent::SessionOpened {
        summary: busy,
        messages: vec![],
        earlier: Box::default(),
        details: SessionDetails::default(),
        team: Box::default(),
        asks: vec![],
        waiting: vec![],
        busy: BusyFor {
            seconds: 75,
            in_this_activity: 12,
        },
    };
    store.apply(event, 100.0);
    let open = store.open.as_ref().unwrap();
    assert_eq!(open.busy_since, Some(25.0));
    assert_eq!(open.seconds_to_wait(103.0), Some(15));
}
