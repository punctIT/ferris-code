use common::{ClientRequest, Earlier, Message, MessageId, Wanted};

use crate::state::store::OpenSession;

#[derive(Default)]
pub(super) struct EarlierPart {
    pub known: Earlier,
    is_asked: bool,
}

impl From<Earlier> for EarlierPart {
    fn from(known: Earlier) -> Self {
        Self {
            known,
            is_asked: false,
        }
    }
}

impl OpenSession {
    pub fn is_whole(&self) -> bool {
        self.earlier.known.count == 0
    }

    pub(super) fn all_cards(&self) -> impl DoubleEndedIterator<Item = &Message> {
        self.earlier.known.cards.iter().chain(&self.messages)
    }

    pub(super) fn card_mut(&mut self, id: MessageId) -> Option<&mut Message> {
        self.earlier.known.cards.iter_mut().find(|m| m.id == id)
    }

    pub fn ask_for_earlier(&mut self, wanted: Wanted) -> Option<ClientRequest> {
        if self.is_whole() || self.earlier.is_asked {
            return None;
        }
        let before = self.messages.first()?.id;
        self.earlier.is_asked = true;
        Some(ClientRequest::ReadEarlier {
            session: self.summary.id,
            before,
            wanted,
        })
    }

    pub fn let_go_before(&mut self, first: MessageId) {
        let place = self.messages.iter().position(|known| known.id == first);
        let Some(place) = place.filter(|_| !self.earlier.is_asked) else {
            return;
        };
        self.earlier.known.add(&self.messages[..place]);
        self.messages.drain(..place);
    }

    pub(super) fn earlier_came(&mut self, before: MessageId, messages: Vec<Message>, left: u32) {
        if self.messages.first().map(|first| first.id) != Some(before) {
            return;
        }
        self.messages.splice(..0, messages);
        self.earlier.is_asked = false;
        let first = self.messages[0].id;
        let known = &mut self.earlier.known;
        known.count = left;
        known.cards.retain(|card| card.id < first);
    }
}
