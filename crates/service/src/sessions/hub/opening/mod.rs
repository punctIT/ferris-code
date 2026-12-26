mod letting_go;

use agent::project::commands::Commands;
use agent::project::files::Journal;
use agent::tools::Kit;
use common::{MessageId, ServerEvent, SessionId, Wanted};

use crate::server::ClientId;
use crate::sessions::hub::publishing::To;
use crate::sessions::hub::{Hub, News};

impl Hub {
    pub(super) fn load(&mut self, app: ClientId, id: SessionId) -> bool {
        match self.read_talk(id) {
            Ok(()) => true,
            Err(problem) => {
                self.complain(To::Only(app), Some(id), problem);
                false
            }
        }
    }

    pub(super) fn read_talk(&mut self, id: SessionId) -> Result<(), String> {
        let place = self.sessions.iter().position(|s| s.summary.id == id);
        let place = place.ok_or("This session no longer exists.")?;
        if self.sessions[place].talk.is_some() {
            return Ok(());
        }
        let talk = self.archive.read(id);
        let talk = talk.map_err(|err| format!("This session can't be opened: {err}"))?;
        if let Some(parent) = self.parent_of(id) {
            self.read_talk(parent)?;
        }
        if !self.sessions[place].has_kit {
            let kit = self.first_kit(id);
            let session = &mut self.sessions[place];
            (session.kit, session.has_kit) = (kit, true);
        }
        self.sessions[place].talk = Some(talk);
        self.may_let_go = true;
        Ok(())
    }

    fn first_kit(&self, id: SessionId) -> Kit {
        let parent = self.parent_of(id).and_then(|parent| self.session(parent));
        match parent {
            Some(parent) if self.is_aside(id) => parent.kit.for_a_side_chat(),
            Some(parent) => parent.kit.for_a_helper(),
            None => self.kit(id),
        }
    }

    pub(super) fn kit(&self, id: SessionId) -> Kit {
        let tell = self.tell.clone();
        let commands = Commands::new(move |process| {
            let _ = tell.send(News::ProcessChanged(id, process));
        });
        Kit {
            journal: Journal::open(self.archive.changes_of(id)).into(),
            commands: commands.into(),
            album: self.archive.album_of(id).into(),
            ..Kit::default()
        }
    }

    pub(super) fn open(&mut self, app: ClientId, id: SessionId) {
        if !self.load(app, id) {
            return;
        }
        self.learn_branch(id);
        let in_the_panel = self.parent_of(id).is_some();
        let mut windows = self.windows.iter_mut();
        if let Some(window) = windows.find(|window| window.app == app) {
            window.opened(id, in_the_panel);
        }
        self.was_opened(id);
        if let Some(session) = self.session(id) {
            let (messages, earlier) = session.newest_page();
            let opened = ServerEvent::SessionOpened {
                summary: session.summary.clone(),
                messages,
                earlier: earlier.into(),
                details: session.details(self.providers.connected()),
                team: session.team().into(),
                asks: self.asks_of(id),
                waiting: session.waiting(),
                busy: session.busy_for(),
            };
            self.emit(To::Only(app), &opened);
        }
    }

    pub(super) fn read_earlier(
        &mut self,
        app: ClientId,
        id: SessionId,
        before: MessageId,
        wanted: Wanted,
    ) {
        if !self.load(app, id) {
            return;
        }
        if let Some(session) = self.session(id) {
            let (messages, left) = session.page_before(before, wanted);
            let read = ServerEvent::EarlierRead {
                session: id,
                before,
                messages,
                left,
            };
            self.emit(To::Only(app), &read);
        }
    }
}
