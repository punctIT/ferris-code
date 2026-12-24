use common::{ClientRequest, SessionId};

use crate::app::FerrisCodeApp;
use crate::app::actions::messages::sending::title_from;
use crate::state::composer::suggestions::AppCommand;
use crate::state::{PreviewKind, PreviewTab};

const UNTITLED: &str = "Side chat";

impl FerrisCodeApp {
    pub(in crate::app::actions) fn words_aside(&self) -> Option<String> {
        let prompts = self.store.prompts(self.state.folder(&self.store));
        let scope = self.state.scope(&self.store);
        let typed = AppCommand::with_words(&self.state.composer.text, prompts, scope);
        let asked = typed.filter(|(command, _)| *command == AppCommand::Btw);
        asked.map(|(_, words)| words.to_owned())
    }

    pub(in crate::app::actions) fn open_aside(&mut self) {
        let Some(session) = self.open_view_session() else {
            return;
        };
        match self.store.asides(session).first().map(|aside| aside.id) {
            Some(aside) => self.show_aside(session, aside),
            None => self.start_aside(String::new()),
        }
    }

    pub(in crate::app::actions) fn start_aside(&mut self, text: String) {
        let Some(session) = self.open_view_session() else {
            return;
        };
        let title = if text.is_empty() {
            UNTITLED.into()
        } else {
            title_from(&text)
        };
        let how = self.state.how_to_answer(&self.store);
        self.request(ClientRequest::StartAside {
            session,
            title,
            text,
            how,
        });
    }

    pub(in crate::app) fn show_aside(&mut self, session: SessionId, aside: SessionId) {
        if self.open_view_session() == Some(session) {
            let kind = PreviewKind::Aside(aside);
            self.state.show_preview(PreviewTab { session, kind });
        }
    }
}
