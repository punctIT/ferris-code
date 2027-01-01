use eframe::egui::Context;

use crate::app::FerrisCodeApp;
use crate::app::window::panels::details_shown;
use crate::state::{PreviewKind, PreviewTab};

impl FerrisCodeApp {
    pub(in crate::app::actions) fn leave_whole_panel(&mut self) -> bool {
        std::mem::take(&mut self.state.preview.whole_window)
    }

    pub(in crate::app::actions) fn turn_whole_panel(&mut self) {
        let whole = &mut self.state.preview.whole_window;
        *whole = !*whole;
    }

    pub(in crate::app::actions) fn turn_sidebar(&mut self) {
        let was_covered = self.leave_whole_panel();
        self.state.sidebar.open = was_covered || !self.state.sidebar.open;
    }

    pub(in crate::app::actions) fn turn_details(&mut self, ctx: &Context) {
        if self.leave_whole_panel() {
            self.state.details.open = true;
            return;
        }
        let window = ctx.content_rect().width();
        let shown = details_shown(window, &self.state, self.preview_shown());
        self.state.details.open = !shown;
        if !shown && !details_shown(window, &self.state, self.preview_shown()) {
            self.state.preview.open = false;
        }
    }

    pub(in crate::app::actions) fn turn_preview(&mut self) {
        let Some(session) = self.open_view_session() else {
            return;
        };
        let known = self.state.preview.active_of(session).cloned();
        if known.is_none() && self.code_session().is_none() {
            self.open_aside();
            return;
        }
        if self.state.preview.is_shown_in(session) {
            self.state.preview.open = false;
            self.state.preview.whole_window = false;
        } else {
            let kind = PreviewKind::Changes;
            let tab = known.unwrap_or(PreviewTab { session, kind });
            self.state.show_preview(tab);
        }
    }

    pub(in crate::app::actions) fn open_preview(&mut self, kind: PreviewKind) {
        let Some(session) = self.open_view_session() else {
            return;
        };
        if let PreviewKind::File(path) = &kind {
            self.request(self.reads_file(session, path));
        }
        self.state.show_preview(PreviewTab { session, kind });
    }

    pub(in crate::app::actions) fn close_line_note(&mut self, path: String) {
        let notes = &mut self.state.preview.notes;
        let session = self.store.open_id();
        let key = session.map(|session| (session, path));
        if let Some(notes) = key.and_then(|key| notes.get_mut(&key)) {
            notes.open = None;
        }
    }
}
