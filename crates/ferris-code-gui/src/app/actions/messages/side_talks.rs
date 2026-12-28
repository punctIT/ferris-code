use eframe::egui;

use common::{ClientRequest, SessionId, WaitingId};

use crate::app::FerrisCodeApp;
use crate::app::actions::messages::sending::title_from;
use crate::state::{Action, TeamLook, Written};
use crate::ui::images::pictures;
use crate::views::side_panels::preview::side_input;

impl FerrisCodeApp {
    pub(in crate::app::actions) fn choose_reader(
        &mut self,
        ctx: &egui::Context,
        session: SessionId,
        reader: Option<SessionId>,
    ) {
        let draft = self.state.preview.drafts.entry(session).or_default();
        draft.reader = reader;
        ctx.memory_mut(|m| m.request_focus(side_input(session)));
    }

    pub(in crate::app::actions) fn look_at_team(&mut self, session: SessionId, look: TeamLook) {
        let draft = self.state.preview.drafts.entry(session).or_default();
        draft.team.turn_to(look);
    }

    pub(in crate::app::actions) fn send_in_side(&mut self, to: SessionId) {
        let talk = self.store.agent.as_ref();
        let talk = talk.filter(|talk| talk.summary.id == to && self.store.online());
        let listens = talk.filter(|talk| talk.summary.is_helper() || !talk.is_busy());
        let Some(talk) = listens else {
            return;
        };
        let is_new = talk.summary.aside && talk.messages.is_empty();
        let Some(text) = self.written_in_side(to) else {
            return;
        };
        if is_new {
            let title = title_from(&text);
            self.request(ClientRequest::RenameSession { session: to, title });
        }
        let pictures = Vec::new();
        self.send_prompt(to, Written { text, pictures });
    }

    pub(in crate::app::actions) fn send_line_note(&mut self, path: String, version: u64) {
        let Some(session) = self.code_session().filter(|_| self.store.online()) else {
            return;
        };
        let notes = self.state.preview.notes.get_mut(&(session, path.clone()));
        if let Some(text) = notes.and_then(|notes| notes.send(&path, version)) {
            let pictures = Vec::new();
            self.send_prompt(session, Written { text, pictures });
        }
    }

    pub(in crate::app::actions) fn send_to_team(&mut self, session: SessionId) {
        let open = self.store.opened(session).filter(|_| self.store.online());
        let Some(open) = open else {
            return;
        };
        let drafts = &self.state.preview.drafts;
        let chosen = drafts.get(&session).and_then(|draft| draft.reader);
        let to = open.reader(chosen).session(session);
        if let Some(text) = self.written_in_side(session) {
            self.request(ClientRequest::TellTeam {
                session,
                to,
                text,
                how: self.state.how_to_answer(&self.store),
            });
        }
    }

    fn written_in_side(&mut self, whose: SessionId) -> Option<String> {
        let draft = self.state.preview.drafts.get_mut(&whose)?;
        let text = draft.text.trim().to_owned();
        draft.text.clear();
        (!text.is_empty()).then_some(text)
    }

    pub(in crate::app::actions) fn edit_waiting(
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

    pub(in crate::app::actions) fn side_talk_in_use(
        &self,
        ctx: &egui::Context,
    ) -> Option<(SessionId, bool)> {
        let talk = self.store.agent.as_ref()?;
        let id = talk.summary.id;
        let in_use = ctx.memory(|m| m.has_focus(side_input(id)));
        in_use.then(|| (id, talk.summary.aside && talk.is_busy()))
    }
}
