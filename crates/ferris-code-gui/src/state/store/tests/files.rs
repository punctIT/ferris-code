use super::*;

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
