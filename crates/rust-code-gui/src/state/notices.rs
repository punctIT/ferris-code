use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use common::SessionId;

pub const MOST: usize = 3;

const SECS: f32 = 6.0;
const LINGER: f32 = 1.5;
const ENTER: f32 = 0.38;
const LEAVE: f32 = 0.26;
const LONGEST_FRAME: f64 = 0.25;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Place {
    #[default]
    Inside,
    Window,
    Pet,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum News {
    AnswerReady,
    AnswerNeeded,
}

impl News {
    pub fn label(self) -> &'static str {
        match self {
            Self::AnswerReady => "Answer ready",
            Self::AnswerNeeded => "Needs your answer",
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Notice {
    pub session: SessionId,
    pub news: News,
    pub title: String,
    pub number: u32,
    presence: f32,
    left: f32,
    leaving: bool,
}

impl Notice {
    pub fn presence(&self) -> f32 {
        self.presence
    }

    pub fn settled(&self) -> bool {
        self.presence >= 1.0 && !self.leaving
    }

    fn pass(&mut self, secs: f32, held: bool, still: bool) {
        let share = |length: f32| if still { 1.0 } else { secs / length };
        if self.leaving {
            self.presence -= share(LEAVE);
            return;
        }
        self.presence = (self.presence + share(ENTER)).min(1.0);
        if held {
            self.left = self.left.max(LINGER);
        } else {
            self.left -= secs;
            self.leaving = self.left <= 0.0;
        }
    }
}

#[derive(Default)]
pub struct Notices {
    list: Vec<Notice>,
    place: Place,
    opened: Option<SessionId>,
    last: Option<f64>,
    raised: u32,
}

impl Notices {
    pub fn raise(&mut self, session: SessionId, news: News, title: &str) {
        self.raised += 1;
        if let Some(known) = self.list.iter_mut().find(|n| n.session == session) {
            known.news = news;
            title.clone_into(&mut known.title);
            known.number = self.raised;
            known.left = SECS;
            known.leaving = false;
            return;
        }
        self.list.push(Notice {
            session,
            news,
            title: title.to_owned(),
            number: self.raised,
            presence: 0.0,
            left: SECS,
            leaving: false,
        });
        let up = self.list.iter().filter(|n| !n.leaving).count();
        let extra = up.saturating_sub(MOST);
        for oldest in self.list.iter_mut().filter(|n| !n.leaving).take(extra) {
            oldest.leaving = true;
        }
    }

    pub fn close(&mut self, session: SessionId) {
        self.keep(|id| id != session);
    }

    pub fn keep(&mut self, wanted: impl Fn(SessionId) -> bool) {
        for notice in &mut self.list {
            notice.leaving |= !wanted(notice.session);
        }
    }

    pub fn open(&mut self, session: SessionId) {
        self.opened = Some(session);
        self.close(session);
    }

    pub fn take_opened(&mut self) -> Option<SessionId> {
        self.opened.take()
    }

    pub fn go(&mut self, place: Place) {
        if self.place == place {
            return;
        }
        self.place = place;
        self.list.retain(|n| !n.leaving);
        for notice in &mut self.list {
            notice.presence = 0.0;
        }
    }

    pub fn place(&self) -> Place {
        self.place
    }

    pub fn pass(&mut self, now: f64, held: bool, still: bool) {
        let secs = self.last.map_or(0.0, |last| now - last);
        let secs = secs.clamp(0.0, LONGEST_FRAME) as f32;
        let shown = match self.place {
            Place::Pet => 1,
            Place::Inside | Place::Window => self.list.len(),
        };
        for notice in self.list.iter_mut().take(shown) {
            notice.pass(secs, held, still);
        }
        self.list.retain(|n| !n.leaving || n.presence > 0.0);
        self.last = (!self.list.is_empty()).then_some(now);
    }

    pub fn list(&self) -> &[Notice] {
        &self.list
    }

    pub fn is_empty(&self) -> bool {
        self.list.is_empty()
    }

    pub fn news(&self) -> bool {
        self.list.iter().any(|n| !n.leaving)
    }
}

#[derive(Clone, Default)]
pub struct SharedNotices(Arc<Mutex<Notices>>);

impl SharedNotices {
    pub fn lock(&self) -> MutexGuard<'_, Notices> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FRAME: f64 = 1.0 / 60.0;

    struct Clock {
        notices: Notices,
        now: f64,
    }

    impl Clock {
        fn with(sessions: &[u64]) -> Self {
            let mut clock = Self {
                notices: Notices::default(),
                now: 100.0,
            };
            for id in sessions {
                clock.raise(*id);
            }
            clock
        }

        fn raise(&mut self, id: u64) {
            self.notices
                .raise(SessionId(id), News::AnswerReady, &format!("Session {id}"));
        }

        fn run(&mut self, secs: f64, held: bool) {
            for _ in 0..(secs / FRAME).round() as usize {
                self.notices.pass(self.now, held, false);
                self.now += FRAME;
            }
        }

        fn up(&self) -> Vec<u64> {
            let up = self.notices.list.iter().filter(|n| !n.leaving);
            up.map(|n| n.session.0).collect()
        }
    }

    #[test]
    fn a_notice_enters_stays_and_leaves_by_itself() {
        let mut clock = Clock::with(&[1]);
        clock.run(0.1, false);
        let entering = clock.notices.list()[0].presence();
        assert!(entering > 0.0 && entering < 1.0, "{entering}");
        clock.run(1.0, false);
        assert!(clock.notices.list()[0].settled());
        clock.run(4.5, false);
        assert_eq!(clock.up(), [1]);
        clock.run(0.55, false);
        assert!(!clock.notices.news() && !clock.notices.is_empty());
        clock.run(0.5, false);
        assert!(clock.notices.is_empty());
    }

    #[test]
    fn the_pointer_keeps_it_up_and_a_moment_longer() {
        let mut clock = Clock::with(&[1]);
        clock.run(5.5, false);
        clock.run(20.0, true);
        assert_eq!(clock.up(), [1]);
        clock.run(1.2, false);
        assert_eq!(clock.up(), [1]);
        clock.run(1.0, false);
        assert!(clock.notices.is_empty());
    }

    #[test]
    fn a_session_has_one_notice_that_starts_over() {
        let mut clock = Clock::with(&[1, 2]);
        clock.run(5.0, false);
        let before = clock.notices.list()[0].number;
        clock
            .notices
            .raise(SessionId(1), News::AnswerNeeded, "Renamed");
        assert_eq!(clock.up(), [1, 2]);
        assert_eq!(clock.notices.list()[0].title, "Renamed");
        assert_ne!(clock.notices.list()[0].number, before);
        clock.run(2.0, false);
        assert_eq!(clock.up(), [1]);
    }

    #[test]
    fn at_most_three_are_up_and_the_oldest_makes_room() {
        let mut clock = Clock::with(&[1, 2, 3]);
        clock.run(1.0, false);
        clock.raise(4);
        assert_eq!(clock.up(), [2, 3, 4]);
        assert_eq!(clock.notices.list().len(), MOST + 1);
        clock.raise(5);
        assert_eq!(clock.up(), [3, 4, 5]);
        clock.run(0.5, false);
        assert_eq!(clock.notices.list().len(), MOST);
    }

    #[test]
    fn closing_and_opening_take_it_away() {
        let mut clock = Clock::with(&[1, 2, 3]);
        clock.run(1.0, false);
        clock.notices.close(SessionId(2));
        clock.notices.open(SessionId(3));
        assert_eq!(clock.up(), [1]);
        assert_eq!(clock.notices.take_opened(), Some(SessionId(3)));
        assert_eq!(clock.notices.take_opened(), None);
        clock.run(0.5, false);
        assert_eq!(clock.notices.list().len(), 1);
        clock.notices.keep(|_| false);
        assert!(!clock.notices.news());
    }

    #[test]
    fn in_a_new_place_it_enters_again_with_the_time_it_had_left() {
        let mut clock = Clock::with(&[1, 2]);
        clock.run(4.0, false);
        clock.notices.close(SessionId(2));
        clock.notices.go(Place::Window);
        assert_eq!(clock.notices.list().len(), 1);
        assert_eq!(clock.notices.list()[0].presence(), 0.0);
        clock.run(1.0, false);
        clock.notices.go(Place::Window);
        assert!(clock.notices.list()[0].settled());
        clock.run(1.5, false);
        assert!(clock.notices.is_empty());
    }

    #[test]
    fn the_pet_tells_them_one_after_another() {
        let mut clock = Clock::with(&[1, 2]);
        clock.notices.go(Place::Pet);
        clock.run(5.0, false);
        assert_eq!(clock.notices.list()[1].presence(), 0.0);
        clock.run(2.0, false);
        assert_eq!(clock.up(), [2]);
        clock.run(5.0, false);
        assert_eq!(clock.up(), [2]);
        clock.run(2.0, false);
        assert!(clock.notices.is_empty());
    }

    #[test]
    fn without_motion_it_appears_and_goes_at_once() {
        let mut notices = Notices::default();
        notices.raise(SessionId(1), News::AnswerReady, "Session");
        notices.pass(0.0, false, true);
        assert!(notices.list()[0].settled());
        notices.close(SessionId(1));
        notices.pass(0.1, false, true);
        assert!(notices.is_empty());
    }

    #[test]
    fn a_long_pause_between_frames_does_not_use_up_its_time() {
        let mut notices = Notices::default();
        notices.raise(SessionId(1), News::AnswerReady, "Session");
        notices.pass(0.0, false, false);
        notices.pass(3600.0, false, false);
        assert!(notices.news());
    }
}
