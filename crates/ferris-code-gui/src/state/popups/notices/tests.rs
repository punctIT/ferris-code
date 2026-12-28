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
