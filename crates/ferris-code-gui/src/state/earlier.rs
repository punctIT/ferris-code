use std::collections::HashMap;

use common::{MessageId, SessionId, Wanted};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum EarlierWish {
    LetGoBefore(MessageId),
    Read(Wanted),
}

#[derive(Default)]
pub struct EarlierWishes {
    of: HashMap<SessionId, EarlierWish>,
}

impl EarlierWishes {
    pub fn add(&mut self, session: SessionId, wish: EarlierWish) {
        let known = self.of.entry(session).or_insert(wish);
        *known = wish.max(*known);
    }

    pub fn take(&mut self) -> impl Iterator<Item = (SessionId, EarlierWish)> + use<> {
        std::mem::take(&mut self.of).into_iter()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nothing_is_let_go_while_someone_reads_it() {
        let let_go = EarlierWish::LetGoBefore(MessageId(7));
        let page = EarlierWish::Read(Wanted::OnePage);
        let everything = EarlierWish::Read(Wanted::Everything);
        let mut wishes = EarlierWishes::default();
        for (session, wish) in [
            (1, let_go),
            (2, let_go),
            (2, page),
            (3, everything),
            (3, page),
            (3, let_go),
        ] {
            wishes.add(SessionId(session), wish);
        }
        let mut kept: Vec<_> = wishes.take().collect();
        kept.sort_unstable();
        let wanted = [(1, let_go), (2, page), (3, everything)];
        assert_eq!(kept, wanted.map(|(id, wish)| (SessionId(id), wish)));
        assert_eq!(wishes.take().count(), 0);
    }
}
