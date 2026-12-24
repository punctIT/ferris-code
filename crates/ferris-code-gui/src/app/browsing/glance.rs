use std::fs;
use std::path::PathBuf;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use eframe::egui::{self, ViewportId};

use common::{ClientRequest, PageSeen, PageWish, SessionId, data};

use crate::app::FerrisCodeApp;
use crate::state::side_panels::preview::site::{Site, host_of};

const TO_START: Duration = Duration::from_secs(2);
const TO_LOAD: Duration = Duration::from_secs(12);
const TO_SETTLE: Duration = Duration::from_secs(1);
const TO_SETTLE_AFTER: Duration = Duration::from_millis(1500);
const TO_ACT: Duration = Duration::from_secs(5);
const TO_DRAW: Duration = Duration::from_secs(4);
const TO_ANSWER: Duration = Duration::from_secs(25);
const NEXT_LOOK: Duration = Duration::from_millis(100);

const NOT_OPEN: &str = "No page is open in the panel. Open one with show_page first.";
const OUT_OF_SIGHT: &str =
    "The page isn't on the user's screen now: they are looking at something else.";
const BROKEN: &str = "The page can't be shown on this computer.";
const ELSEWHERE: &str =
    "The panel shows another site now. Look at it with see_page before you use it.";
const NOT_DONE: &str = "The page didn't let this be done. Look at it again with see_page.";
const NOTHING: &str = "The page didn't let itself be read. Try again.";

pub(super) struct Glance {
    session: SessionId,
    wish: PageWish,
    since: Instant,
    acting: Option<Instant>,
    has_acted: bool,
    refused: Option<String>,
    settled: Option<Instant>,
    taken: Option<Instant>,
    seen: Option<Option<PageSeen>>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Step {
    Wait,
    Act,
    Look,
    WithoutPicture,
    Refuse(&'static str),
}

impl Glance {
    fn new(session: SessionId, wish: PageWish, now: Instant) -> Self {
        Self {
            session,
            wish,
            since: now,
            acting: None,
            has_acted: false,
            refused: None,
            settled: None,
            taken: None,
            seen: None,
        }
    }

    pub(super) fn is_of(&self, session: SessionId) -> bool {
        self.session == session
    }

    pub(super) fn seen(&mut self, seen: Option<PageSeen>) {
        self.seen = Some(seen);
    }

    pub(super) fn acted(&mut self, how: Result<(), String>, now: Instant) {
        self.acting = None;
        self.has_acted = true;
        self.since = now;
        self.refused = how.err();
    }

    fn next(&mut self, now: Instant, site: Option<&Site>, has_started: bool) -> Step {
        let waited = now.saturating_duration_since(self.since);
        let Some(site) = site else {
            return Step::Refuse(NOT_OPEN);
        };
        if site.trouble.is_some() {
            return Step::Refuse(BROKEN);
        }
        if waited >= TO_ANSWER {
            return Step::Refuse(NOTHING);
        }
        if !has_started {
            return if waited < TO_START {
                Step::Wait
            } else {
                Step::Refuse(OUT_OF_SIGHT)
            };
        }
        if let Some(taken) = self.taken {
            return if now.saturating_duration_since(taken) < TO_DRAW {
                Step::Wait
            } else {
                Step::WithoutPicture
            };
        }
        if let Some(acting) = self.acting {
            return if now.saturating_duration_since(acting) < TO_ACT {
                Step::Wait
            } else {
                Step::Refuse(NOT_DONE)
            };
        }
        if site.busy && waited < TO_LOAD {
            self.settled = None;
            return Step::Wait;
        }
        if let Some(act) = self.wish.act.as_ref().filter(|_| !self.has_acted) {
            if host_of(&site.address).as_ref() != Some(&act.site) {
                return Step::Refuse(ELSEWHERE);
            }
            self.acting = Some(now);
            return Step::Act;
        }
        let to_settle = if self.has_acted {
            TO_SETTLE_AFTER
        } else {
            TO_SETTLE
        };
        let settled = *self.settled.get_or_insert(now);
        if now.saturating_duration_since(settled) < to_settle {
            return Step::Wait;
        }
        self.taken = Some(now);
        Step::Look
    }
}

fn new_picture() -> Option<PathBuf> {
    let folder = data::pasted_in(&data::folder()?);
    fs::create_dir_all(&folder).ok()?;
    let now = SystemTime::now().duration_since(UNIX_EPOCH).ok()?;
    Some(folder.join(format!("page-{}.png", now.as_millis())))
}

impl FerrisCodeApp {
    pub(in crate::app) fn page_wanted(&mut self, session: SessionId, wish: PageWish) {
        self.browsing.glance = Some(Glance::new(session, wish, Instant::now()));
    }

    pub(super) fn keep_glancing(&mut self, ctx: &egui::Context) {
        let Some(glance) = &mut self.browsing.glance else {
            return;
        };
        let session = glance.session;
        let known = self.store.session(session);
        if !known.is_some_and(|known| known.activity.is_busy()) {
            self.browsing.glance = None;
            return;
        }
        if let Some(why) = glance.refused.take() {
            self.page_seen(session, Err(why));
            return;
        }
        if let Some(seen) = glance.seen.take() {
            self.page_seen(session, seen.ok_or_else(|| NOTHING.into()));
            return;
        }
        let site = self.state.preview.sites.get(&session);
        let page = self.browsing.page.as_mut();
        let page = page.filter(|page| page.session == session);
        match (glance.next(Instant::now(), site, page.is_some()), page) {
            (Step::Act, Some(page)) => {
                if let Some(act) = &glance.wish.act {
                    page.browser.act(act.deed.clone());
                }
            }
            (Step::Look, Some(page)) => {
                let picture = glance.wish.picture.then(new_picture).flatten();
                page.browser.look(glance.wish.most_bytes, picture);
            }
            (Step::WithoutPicture, Some(page)) => page.browser.do_without_picture(),
            (Step::Refuse(why), _) => {
                self.page_seen(session, Err(why.into()));
                return;
            }
            _ => {}
        }
        ctx.request_repaint_after_for(NEXT_LOOK, ViewportId::ROOT);
    }

    fn page_seen(&mut self, session: SessionId, page: Result<PageSeen, String>) {
        self.browsing.glance = None;
        self.connection
            .send(ClientRequest::PageSeen { session, page });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use common::{PageAct, PageDeed};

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
}
