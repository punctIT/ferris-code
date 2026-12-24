use eframe::egui;

use common::{Activity, SessionId};

use crate::app::FerrisCodeApp;
use crate::state::popups::notices::{News, Place};
use crate::state::store::Store;

impl FerrisCodeApp {
    pub(in crate::app) fn announce(&mut self, ctx: &egui::Context, session: SessionId, news: News) {
        if !self.state.prefs.announce_answers || self.watched_session(ctx) == Some(session) {
            return;
        }
        if let Some(summary) = self.store.session(session) {
            let mut notices = self.state.notices.lock();
            notices.raise(session, news, &summary.title);
        }
    }

    pub(in crate::app) fn keep_notices(&mut self, ctx: &egui::Context) {
        let wanted = self.state.prefs.announce_answers;
        let watched = self.watched_session(ctx);
        self.state
            .notices
            .lock()
            .keep(|id| wanted && watched != Some(id) && is_waiting(&self.store, id));
    }

    pub(in crate::app) fn open_from_notice(&mut self) -> bool {
        let opened = self.state.notices.lock().take_opened();
        if let Some(session) = opened {
            self.state.settings.open = false;
            self.state.search.open = false;
            self.open_session(session);
        }
        opened.is_some()
    }

    pub(in crate::app) fn show_notices(&mut self, ctx: &egui::Context) {
        let place = self.notice_place(ctx);
        let waiting = {
            let mut notices = self.state.notices.lock();
            notices.go(place);
            !notices.is_empty()
        };
        if waiting && place == Place::Window {
            let ferris = self.state.prefs.show_mascot;
            self.notice_window
                .show(ctx, ferris, self.state.reduce_motion);
        } else {
            self.notice_window.hide();
        }
    }

    pub(in crate::app) fn notices_wait_for_window(&self, ctx: &egui::Context) -> bool {
        self.notice_place(ctx) == Place::Window
            && !self.notice_window.is_shown()
            && self.state.notices.lock().news()
    }

    fn notice_place(&self, ctx: &egui::Context) -> Place {
        if self.hidden && self.wants_desktop_ferris() {
            Place::Pet
        } else if self.in_front(ctx) {
            Place::Inside
        } else {
            Place::Window
        }
    }

    fn watched_session(&self, ctx: &egui::Context) -> Option<SessionId> {
        self.open_view_session().filter(|_| self.in_front(ctx))
    }

    pub(in crate::app) fn in_front(&self, ctx: &egui::Context) -> bool {
        !self.hidden
            && ctx.input(|i| {
                let window = i.viewport();
                let has_focus = window.focused.unwrap_or(i.focused);
                window.minimized != Some(true) && (has_focus || self.browsing.has_focus())
            })
    }
}

fn is_waiting(store: &Store, session: SessionId) -> bool {
    store
        .session(session)
        .is_some_and(|s| s.activity == Activity::NeedsInput || !s.activity.is_busy())
}

#[cfg(test)]
mod tests {
    use common::{ServerEvent, SessionKind, SessionSummary};

    use super::*;
    use crate::state::popups::notices::Notices;

    const ID: SessionId = SessionId(1);

    fn becomes(store: &mut Store, activity: Activity) {
        let session = ID;
        store.apply(ServerEvent::ActivityChanged { session, activity }, 0.0);
    }

    fn announced() -> (Store, Notices) {
        let mut store = Store::default();
        store.sessions.push(SessionSummary {
            id: ID,
            kind: SessionKind::Code,
            title: "Session".into(),
            pinned: false,
            activity: Activity::Working,
            workspace: None,
            parent: None,
            aside: false,
            choice: None,
        });
        becomes(&mut store, Activity::Done);
        let mut notices = Notices::default();
        notices.raise(ID, News::AnswerReady, "Session");
        (store, notices)
    }

    #[test]
    fn a_notice_outlives_the_moment_the_session_is_done() {
        let (mut store, mut notices) = announced();
        for frame in 0..60 * 7 {
            let now = f64::from(frame) / 60.0;
            if now >= 3.5 {
                becomes(&mut store, Activity::Idle);
            }
            notices.keep(|id| is_waiting(&store, id));
            notices.pass(now, false, false);
            assert_eq!(notices.news(), now < 6.0, "after {now} s");
        }
    }

    #[test]
    fn a_new_prompt_or_a_deleted_session_takes_it_away() {
        for activity in [Activity::Thinking, Activity::Working] {
            let (mut store, mut notices) = announced();
            becomes(&mut store, activity);
            notices.keep(|id| is_waiting(&store, id));
            assert!(!notices.news());
        }
        let (mut store, mut notices) = announced();
        store.sessions.clear();
        notices.keep(|id| is_waiting(&store, id));
        assert!(!notices.news());
    }
}
