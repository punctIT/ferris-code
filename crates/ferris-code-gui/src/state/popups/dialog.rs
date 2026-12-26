use common::{MessageId, Picture, SessionDetails, SessionId, SessionSummary, Workspace};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Dialog {
    NotYet(&'static str),
    PlanInUse(String),
    Picture(Picture),
    Trust(Workspace),
    FullAuto {
        as_usual: bool,
    },
    Rename {
        session: SessionId,
        title: String,
        focus: bool,
    },
    Delete {
        session: SessionId,
        title: String,
        is_aside: bool,
    },
    DeleteGroup {
        name: String,
        sessions: Vec<SessionId>,
        at_work: usize,
        pinned_stay: bool,
    },
    RemoveWorkspace {
        folder: String,
        name: String,
        sessions: Vec<SessionId>,
        at_work: usize,
    },
    RemoveTheme {
        id: String,
        name: String,
    },
    Undo {
        session: SessionId,
        message: MessageId,
        files: u32,
        more_after: bool,
    },
}

impl Dialog {
    pub fn rename(session: &SessionSummary) -> Self {
        Self::Rename {
            session: session.id,
            title: session.title.clone(),
            focus: true,
        }
    }

    pub fn delete(session: &SessionSummary) -> Self {
        Self::Delete {
            session: session.id,
            title: session.title.clone(),
            is_aside: session.aside,
        }
    }

    pub fn undo(session: SessionId, details: &SessionDetails, message: MessageId) -> Option<Self> {
        let changed = &details.changed_by;
        let known = changed.iter().find(|by| by.message == message)?;
        Some(Self::Undo {
            session,
            message,
            files: known.files,
            more_after: changed.iter().any(|by| by.message > message),
        })
    }

    pub fn is_about(&self, id: SessionId) -> bool {
        match self {
            Self::NotYet(_)
            | Self::PlanInUse(_)
            | Self::Picture(_)
            | Self::Trust(_)
            | Self::FullAuto { .. }
            | Self::DeleteGroup { .. }
            | Self::RemoveWorkspace { .. }
            | Self::RemoveTheme { .. } => false,
            Self::Rename { session, .. }
            | Self::Delete { session, .. }
            | Self::Undo { session, .. } => *session == id,
        }
    }
}

#[cfg(test)]
mod tests {
    use common::ChangedBy;

    use super::*;

    #[test]
    fn undoing_says_when_later_changes_go_too() {
        let changed = |message, files| ChangedBy {
            message: MessageId(message),
            files,
        };
        let details = SessionDetails {
            changed_by: vec![changed(1, 2), changed(5, 1)],
            ..SessionDetails::default()
        };
        let session = SessionId(7);
        let ask = |message| Dialog::undo(session, &details, MessageId(message));
        let undo = |message, files, more_after| Dialog::Undo {
            session,
            message: MessageId(message),
            files,
            more_after,
        };
        assert_eq!(ask(1), Some(undo(1, 2, true)));
        assert_eq!(ask(5), Some(undo(5, 1, false)));
        assert_eq!(ask(3), None);
        assert!(undo(5, 1, false).is_about(session));
    }
}
