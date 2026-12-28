use common::{PageAct, PageDeed};

use super::*;
use crate::platform::web::{News, Trouble};

fn after(start: Instant, seconds: f32) -> Instant {
    start + Duration::from_secs_f32(seconds)
}

#[test]
fn a_page_is_looked_at_once_after_it_settles() {
    let start = Instant::now();
    let mut glance = Glance::new(SessionId(1), PageWish::default(), start);
    let mut site = Site::default();
    site.go_to("http://localhost:3000/".into());
    let mut at = |seconds, site: &Site| glance.next(after(start, seconds), Some(site), true);
    assert_eq!(at(1.0, &site), Step::Wait);
    site.hear(News::Busy(false));
    assert_eq!(at(3.0, &site), Step::Wait);
    assert_eq!(at(4.1, &site), Step::Look);
    assert_eq!(at(4.5, &site), Step::Wait);
    assert_eq!(at(8.2, &site), Step::WithoutPicture);
    assert_eq!(at(26.0, &site), Step::Refuse(NOTHING));
}

#[test]
fn a_page_that_never_stops_loading_is_looked_at_anyway() {
    let start = Instant::now();
    let mut glance = Glance::new(SessionId(1), PageWish::default(), start);
    let mut site = Site::default();
    site.go_to("https://example.com/".into());
    let mut at = |seconds| glance.next(after(start, seconds), Some(&site), true);
    assert_eq!(at(11.0), Step::Wait);
    assert_eq!(at(12.1), Step::Wait);
    assert_eq!(at(13.2), Step::Look);
}

#[test]
fn what_is_not_there_is_not_waited_for() {
    let start = Instant::now();
    let mut glance = Glance::new(SessionId(1), PageWish::default(), start);
    assert_eq!(glance.next(start, None, false), Step::Refuse(NOT_OPEN));
    let mut site = Site::default();
    assert_eq!(glance.next(start, Some(&site), false), Step::Wait);
    let later = after(start, 2.0);
    assert_eq!(
        glance.next(later, Some(&site), false),
        Step::Refuse(OUT_OF_SIGHT)
    );
    site.hear(News::Broken(Trouble::NoEngine));
    assert_eq!(glance.next(start, Some(&site), true), Step::Refuse(BROKEN));
}

#[test]
fn a_page_is_used_before_it_is_looked_at() {
    let start = Instant::now();
    let act = PageAct {
        site: "example.com".into(),
        deed: PageDeed::Press(3),
    };
    let wish = PageWish {
        act: Some(act),
        ..PageWish::default()
    };
    let mut glance = Glance::new(SessionId(1), wish.clone(), start);
    let mut site = Site::default();
    site.go_to("https://www.example.com/a".into());
    site.hear(News::Busy(false));
    let at = |seconds| after(start, seconds);
    assert_eq!(glance.next(at(0.1), Some(&site), true), Step::Act);
    assert_eq!(glance.next(at(0.2), Some(&site), true), Step::Wait);
    glance.acted(Ok(()), at(1.0));
    assert_eq!(glance.next(at(1.1), Some(&site), true), Step::Wait);
    assert_eq!(glance.next(at(2.7), Some(&site), true), Step::Look);

    let mut stuck = Glance::new(SessionId(1), wish.clone(), start);
    stuck.next(at(0.1), Some(&site), true);
    assert_eq!(
        stuck.next(at(5.2), Some(&site), true),
        Step::Refuse(NOT_DONE)
    );
    site.hear(News::Address("https://other.example.org/".into()));
    let mut late = Glance::new(SessionId(1), wish, start);
    assert_eq!(
        late.next(at(0.1), Some(&site), true),
        Step::Refuse(ELSEWHERE)
    );
}
