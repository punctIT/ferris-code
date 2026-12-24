use common::{HowToAnswer, ServerEvent, SessionId};

use crate::server::ClientId;
use crate::sessions::hub::Hub;
use crate::sessions::hub::answering::Asked;
use crate::sessions::hub::publishing::To;
use crate::sessions::session::Session;
use crate::sessions::session::archive::Talk;

impl Hub {
    pub(in crate::sessions::hub) fn start_aside(
        &mut self,
        app: ClientId,
        id: SessionId,
        title: String,
        asked: Asked,
        how: &HowToAnswer,
    ) {
        if !self.load(app, id) {
            return;
        }
        let Some(session) = self.session(id).filter(|s| s.summary.parent.is_none()) else {
            return;
        };
        let kit = session.kit.for_a_side_chat();
        let mut header = session.header();
        header.title = title;
        header.pinned = false;
        header.parent = Some(id);
        header.aside = true;
        header.choice = Some(how.choice.clone());
        let (aside, saved) = self.archive.create(&header);
        let mut session = Session::new(aside, header, Some(Talk::default()));
        session.kit = kit;
        self.sessions.push(session);
        self.emit(To::Everyone, &ServerEvent::Sessions(self.summaries()));
        if let Err(err) = saved {
            self.not_saved(aside, &err);
        }
        self.prompt(app, aside, asked, how);
        let started = ServerEvent::AsideStarted { session: id, aside };
        self.emit(To::Only(app), &started);
    }

    pub(in crate::sessions::hub) fn is_aside(&self, id: SessionId) -> bool {
        self.session(id).is_some_and(|s| s.summary.aside)
    }
}
