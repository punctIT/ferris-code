use eframe::egui;

use common::{ClientRequest, SessionId, WaitingId};

use crate::app::FerrisCodeApp;
use crate::app::actions::title_from;
use crate::state::{Action, Written};
use crate::ui::pictures;
use crate::views::side_panels::preview::side_input;

impl FerrisCodeApp {
    pub(super) fn send_in_side(&mut self, to: SessionId) {
        let talk = self.store.agent.as_ref();
        let talk = talk.filter(|talk| talk.summary.id == to && self.store.online());
        let listens = talk.filter(|talk| talk.summary.is_helper() || !talk.is_busy());
        let Some(talk) = listens else {
            return;
        };
        let is_new = talk.summary.aside && talk.messages.is_empty();
        let Some(draft) = self.state.preview.drafts.get_mut(&to) else {
            return;
        };
        let text = draft.text.trim().to_owned();
        if text.is_empty() {
            return;
        }
        draft.text.clear();
        if is_new {
            let title = title_from(&text);
            self.request(ClientRequest::RenameSession { session: to, title });
        }
        let pictures = Vec::new();
        self.send_prompt(to, Written { text, pictures });
    }

    pub(super) fn edit_waiting(
        &mut self,
        ctx: &egui::Context,
        session: SessionId,
        message: WaitingId,
    ) {
        let open = self.store.opened(session);
        let Some(waiting) = open.and_then(|open| open.waiting(message)) else {
            return;
        };
        let text = waiting.text.clone();
        if self.store.open_id() == Some(session) {
            let pictures = waiting.pictures.iter();
            let pictures = pictures.filter_map(|picture| pictures::path_of(ctx, picture));
            let pictures = pictures.map(|path| path.display().to_string()).collect();
            self.state.composer.take_back(Written { text, pictures });
        } else {
            let draft = self.state.preview.drafts.entry(session).or_default();
            draft.take_back(&text);
            ctx.memory_mut(|m| m.request_focus(side_input(session)));
        }
        self.handle(ctx, vec![Action::DropWaiting { session, message }]);
    }

    pub(super) fn side_talk_in_use(&self, ctx: &egui::Context) -> Option<(SessionId, bool)> {
        let talk = self.store.agent.as_ref()?;
        let id = talk.summary.id;
        let in_use = ctx.memory(|m| m.has_focus(side_input(id)));
        in_use.then(|| (id, talk.summary.aside && talk.is_busy()))
    }
}
