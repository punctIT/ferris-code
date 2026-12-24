use common::{
    Ask, AskAbout, AskId, Block, BusyFor, Correspondent, FileChange, Letter, Message, MessageId,
    Process, ProcessId, Question, Role, ServerEvent, SessionDetails, Subagent, SubagentKind,
    SubagentState, Thoughts, ToolCall, ToolKind, ToolOutput, ToolStatus, WaitingId, WaitingMessage,
};

use super::*;
use crate::state::PlanId;

fn summary(id: u64) -> SessionSummary {
    SessionSummary {
        id: SessionId(id),
        kind: SessionKind::Code,
        title: "t".into(),
        pinned: false,
        activity: Activity::Idle,
        workspace: None,
        parent: None,
        aside: false,
        choice: None,
    }
}

#[test]
fn streams_text_into_the_last_block() {
    let mut store = Store::default();
    store.apply(
        ServerEvent::SessionOpened {
            summary: summary(1),
            messages: vec![],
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
fn nothing_keeps_running_after_the_service_is_lost() {
    let mut store = Store::default();
    let mut busy = summary(1);
    busy.activity = Activity::Working;
    store.sessions.push(busy.clone());
    let process = Process {
        id: ProcessId(5),
        command: "cargo watch".into(),
        status: common::ProcessStatus::Running,
        elapsed_secs: 10,
        output: vec![],
    };
    let opened = ServerEvent::SessionOpened {
        summary: busy,
        messages: vec![],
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

#[test]
fn an_answer_is_ready_once_for_each_prompt() {
    let mut store = Store::default();
    store.sessions.push(summary(1));
    let mut ready = |id, activity| {
        let session = SessionId(id);
        let event = ServerEvent::ActivityChanged { session, activity };
        matches!(store.apply(event, 0.0), Applied::AnswerReady(s) if s == session)
    };
    assert!(!ready(1, Activity::Thinking));
    assert!(!ready(1, Activity::Working));
    assert!(ready(1, Activity::Done));
    assert!(!ready(1, Activity::Done));
    assert!(!ready(1, Activity::Working));
    assert!(!ready(1, Activity::Idle));
    assert!(!ready(2, Activity::Done));
}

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
fn the_newest_side_chat_comes_first() {
    let mut store = Store::default();
    let child = |id, parent, aside| SessionSummary {
        parent: Some(SessionId(parent)),
        aside,
        ..summary(id)
    };
    store.sessions = vec![
        child(2, 1, true),
        summary(1),
        child(3, 1, false),
        child(4, 1, true),
        child(6, 5, true),
    ];
    let asides = store.asides(SessionId(1));
    let asides: Vec<u64> = asides.iter().map(|aside| aside.id.0).collect();
    assert_eq!(asides, [4, 2]);
    assert_eq!(store.conversations().count(), 1);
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

fn opened(store: &mut Store, asks: Vec<Ask>) {
    store.sessions = vec![summary(1), summary(2)];
    let event = ServerEvent::SessionOpened {
        summary: summary(1),
        messages: vec![],
        details: SessionDetails::default(),
        team: Box::default(),
        asks,
        waiting: vec![],
        busy: BusyFor::default(),
    };
    store.apply(event, 0.0);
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

#[test]
fn a_page_opens_when_the_agent_has_shown_it() {
    let mut store = Store::default();
    opened(&mut store, vec![]);
    let mut tell = |session, kind, status| {
        let event = ServerEvent::BlockAdded {
            session: SessionId(session),
            message: MessageId(1),
            block: Block::Tool(ToolCall {
                kind,
                target: "https://example.com/".into(),
                status,
                note: None,
                output: ToolOutput::None,
            }),
        };
        match store.apply(event, 0.0) {
            Applied::PageShown { session, address } => Some((session.0, address)),
            _ => None,
        }
    };
    let shown = Some((1, "https://example.com/".to_owned()));
    assert_eq!(tell(1, ToolKind::Show, ToolStatus::Passed), shown);
    assert_eq!(tell(1, ToolKind::Show, ToolStatus::Waiting), None);
    assert_eq!(tell(1, ToolKind::Show, ToolStatus::Denied), None);
    assert_eq!(tell(1, ToolKind::Web, ToolStatus::Passed), None);
    assert_eq!(tell(2, ToolKind::Show, ToolStatus::Passed), None);
}

#[test]
fn changed_files_are_noticed_only_when_they_change() {
    let mut store = Store::default();
    opened(&mut store, vec![]);
    let mut tell = |session, added| {
        let changes = vec![FileChange {
            path: "src/main.rs".into(),
            added,
            removed: 0,
        }];
        let details = SessionDetails {
            changes,
            ..SessionDetails::default()
        };
        let session = SessionId(session);
        let event = ServerEvent::DetailsChanged { session, details };
        matches!(store.apply(event, 0.0), Applied::FilesChanged(s) if s == session)
    };
    assert!(tell(1, 1));
    assert!(!tell(1, 1));
    assert!(tell(1, 2));
    assert!(!tell(2, 9));
}

#[test]
fn a_session_changes_and_disappears_everywhere() {
    let mut store = Store::default();
    opened(&mut store, vec![]);
    let renamed = SessionSummary {
        title: "New name".into(),
        pinned: true,
        ..summary(1)
    };
    store.apply(ServerEvent::SessionChanged(renamed.clone()), 0.0);
    assert_eq!(store.session(SessionId(1)), Some(&renamed));
    assert_eq!(store.open.as_ref().unwrap().summary, renamed);
    let answer = store.apply(ServerEvent::SessionDeleted(SessionId(1)), 0.0);
    assert!(matches!(answer, Applied::SessionDeleted(SessionId(1))));
    assert!(store.open.is_none() && store.sessions.len() == 1);
}

fn ended(kind: ToolKind, status: ToolStatus) -> bool {
    let event = ServerEvent::BlockUpdated {
        session: SessionId(1),
        message: MessageId(1),
        index: 0,
        block: Block::Tool(ToolCall {
            kind,
            target: "a.html".into(),
            status,
            note: None,
            output: ToolOutput::None,
        }),
    };
    event.may_have_changed_files()
}

#[test]
fn open_files_are_read_again_after_what_can_change_them() {
    assert!(ended(ToolKind::Edit, ToolStatus::Passed));
    assert!(ended(ToolKind::Write, ToolStatus::Passed));
    assert!(ended(ToolKind::Command, ToolStatus::Failed));
    assert!(!ended(ToolKind::Command, ToolStatus::Running));
    assert!(!ended(ToolKind::Edit, ToolStatus::Failed));
    assert!(!ended(ToolKind::Read, ToolStatus::Passed));
}
