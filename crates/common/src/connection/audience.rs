use crate::{Block, ServerEvent, SessionId};

impl ServerEvent {
    pub fn only_where_open(&self) -> Option<SessionId> {
        match self {
            Self::MessageStarted { session, .. }
            | Self::MessageChanged { session, .. }
            | Self::MessageRemoved { session, .. }
            | Self::BlockAdded { session, .. }
            | Self::BlockUpdated { session, .. }
            | Self::TextDelta { session, .. }
            | Self::LetterWritten { session, .. }
            | Self::TeamTasksChanged { session, .. }
            | Self::AskOpened { session, .. }
            | Self::AskClosed { session, .. }
            | Self::WaitingChanged { session, .. }
            | Self::DetailsChanged { session, .. }
            | Self::ProcessUpdated { session, .. } => {
                (!self.may_have_changed_files()).then_some(*session)
            }
            _ => None,
        }
    }

    pub fn may_have_changed_files(&self) -> bool {
        matches!(self, Self::BlockUpdated { block: Block::Tool(call), .. } if call.may_have_changed_files())
    }
}
