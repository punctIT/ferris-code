use agent::provider::ChatMessage;
use common::{Earlier, Message, MessageId, Wanted, start_of_page};

use crate::sessions::session::Session;

type Kept = (Message, Vec<ChatMessage>);

impl Session {
    pub fn newest_page(&self) -> (Vec<Message>, Earlier) {
        let kept = self.kept();
        let (before, page) = kept.split_at(start_of_page(messages(kept)));
        let mut earlier = Earlier::default();
        earlier.add(messages(before));
        (messages(page).cloned().collect(), earlier)
    }

    pub fn page_before(&self, first: MessageId, wanted: Wanted) -> (Vec<Message>, u32) {
        let kept = self.kept();
        let end = kept.iter().position(|(message, _)| message.id >= first);
        let kept = &kept[..end.unwrap_or(kept.len())];
        let start = match wanted {
            Wanted::OnePage => start_of_page(messages(kept)),
            Wanted::Everything => 0,
        };
        let (before, page) = kept.split_at(start);
        let left = u32::try_from(before.len()).unwrap_or(u32::MAX);
        (messages(page).cloned().collect(), left)
    }

    fn kept(&self) -> &[Kept] {
        self.talk.as_ref().map_or(&[], |talk| &talk.messages)
    }
}

fn messages(kept: &[Kept]) -> impl DoubleEndedIterator<Item = &Message> + ExactSizeIterator {
    kept.iter().map(|(message, _)| message)
}

#[cfg(test)]
mod tests {
    use common::{Block, Role, SessionId, SessionKind};

    use super::*;
    use crate::sessions::session::archive::{Header, Talk};

    const PAGE: usize = 48 * 1024;
    const MOST_MESSAGES: usize = 40;

    fn said(id: u64, role: Role, size: usize) -> Kept {
        let message = Message {
            id: MessageId(id),
            role,
            blocks: vec![Block::Text("a".repeat(size))],
        };
        (message, Vec::new())
    }

    fn talk(sizes: &[usize]) -> Vec<Kept> {
        let turns = (1..).step_by(2).zip(sizes);
        let turns = turns.flat_map(|(id, size)| {
            [
                said(id, Role::User, 5),
                said(id + 1, Role::Assistant, *size),
            ]
        });
        turns.collect()
    }

    fn session(messages: Vec<Kept>) -> Session {
        let header = Header::new(SessionKind::Chat, "Talk".into(), None);
        let talk = Talk {
            messages,
            ..Talk::default()
        };
        Session::new(SessionId(1), header, Some(talk))
    }

    fn numbers(page: &[Message]) -> Vec<u64> {
        page.iter().map(|message| message.id.0).collect()
    }

    #[test]
    fn a_short_talk_comes_whole() {
        let (page, earlier) = session(talk(&[900; 8])).newest_page();
        assert_eq!((page.len(), earlier), (16, Earlier::default()));
        let (page, earlier) = session(Vec::new()).newest_page();
        assert_eq!((page.len(), earlier), (0, Earlier::default()));
    }

    #[test]
    fn a_page_begins_with_a_question_and_the_next_one_ends_before_it() {
        let session = session(talk(&[PAGE, 10, PAGE, 10]));
        let (page, earlier) = session.newest_page();
        assert_eq!((numbers(&page), earlier.count), (vec![5, 6, 7, 8], 4));
        let before = page[0].id;
        let (page, left) = session.page_before(before, Wanted::OnePage);
        assert_eq!((numbers(&page), left), (vec![1, 2, 3, 4], 0));
        let (page, left) = session.page_before(MessageId(8), Wanted::Everything);
        assert_eq!((numbers(&page), left), ((1..8).collect(), 0));
        let (page, left) = session.page_before(MessageId(1), Wanted::OnePage);
        assert_eq!((page.len(), left), (0, 0));
    }

    #[test]
    fn many_small_messages_come_in_pages_too() {
        let session = session(talk(&[10; 50]));
        let (page, earlier) = session.newest_page();
        assert_eq!((page.len(), earlier.count), (MOST_MESSAGES, 60));
        let (page, left) = session.page_before(page[0].id, Wanted::OnePage);
        assert_eq!((page.len(), left), (MOST_MESSAGES, 20));
    }
}
