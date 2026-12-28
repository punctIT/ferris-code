#[cfg(test)]
mod tests;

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
