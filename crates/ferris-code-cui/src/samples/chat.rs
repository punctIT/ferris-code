use common::{Block, BusyFor, Message, MessageId, Role, ServerEvent, SessionDetails};

use crate::samples::world::summary;

pub const A_CHAT: u64 = 15;

const ANSWER: &str =
    "The **moon** pulls on the sea. The side of the Earth that faces it rises a little, and so does \
the side that faces away.

The Earth turns under these two hills of water, so most beaches see:

- two *high* tides a day
- two *low* tides a day, about six hours after

When the sun and the moon pull in one line, the tides are the largest.";

pub fn a_chat() -> ServerEvent {
    let message = |id, role, text: &str| Message {
        id: MessageId(id),
        role,
        blocks: vec![Block::Text(text.into())],
    };
    ServerEvent::SessionOpened {
        summary: summary(A_CHAT, "How do tides work?", None),
        messages: vec![
            message(1, Role::User, "How do tides work?"),
            message(2, Role::Assistant, ANSWER),
        ],
        earlier: Box::default(),
        details: SessionDetails::default(),
        team: Box::default(),
        asks: Vec::new(),
        waiting: Vec::new(),
        busy: BusyFor::default(),
    }
}
