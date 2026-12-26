use super::*;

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
