use std::collections::HashMap;

use common::{MessageId, ServerEvent, SessionId};

use crate::desk::BlockKey;

#[derive(Default)]
pub struct Marks {
    count: u64,
    blocks: HashMap<BlockKey, u64>,
    whole: HashMap<SessionId, u64>,
    all: u64,
}

pub enum Touched {
    Something,
    LastBlock(SessionId, MessageId),
    Block(BlockKey),
    Whole(SessionId),
}

impl Touched {
    pub fn by(event: &ServerEvent) -> Self {
        match event {
            ServerEvent::TextDelta {
                session, message, ..
            }
            | ServerEvent::BlockAdded {
                session, message, ..
            } => Self::LastBlock(*session, *message),
            ServerEvent::BlockUpdated {
                session,
                message,
                index,
                ..
            } => Self::Block(BlockKey {
                session: *session,
                message: *message,
                block: *index,
            }),
            ServerEvent::MessageChanged { session, .. }
            | ServerEvent::MessageRemoved { session, .. }
            | ServerEvent::EarlierRead { session, .. } => Self::Whole(*session),
            ServerEvent::SessionOpened { summary, .. } => Self::Whole(summary.id),
            _ => Self::Something,
        }
    }
}

impl Marks {
    pub fn count(&self) -> u64 {
        self.count
    }

    pub fn something_changed(&mut self) {
        self.count += 1;
    }

    pub fn block_changed(&mut self, key: BlockKey) {
        self.count += 1;
        self.blocks.insert(key, self.count);
    }

    pub fn whole_changed(&mut self, session: SessionId) {
        self.count += 1;
        self.whole.insert(session, self.count);
        self.blocks.retain(|key, _| key.session != session);
    }

    pub fn all_changed(&mut self) {
        self.count += 1;
        self.all = self.count;
    }

    pub fn of(&self, key: BlockKey) -> u64 {
        let block = self.blocks.get(&key).copied().unwrap_or_default();
        let whole = self.whole.get(&key.session).copied().unwrap_or_default();
        block.max(whole).max(self.all)
    }
}
