use std::io;

use common::{MessageId, SessionId};

use crate::sessions::hub::Hub;
use crate::sessions::hub::publishing::To;
use crate::sessions::session::archive::Record;
use crate::storage::log;

impl Hub {
    pub(in crate::sessions::hub) fn not_saved(&mut self, id: SessionId, err: &io::Error) {
        if let Some(session) = self.session_mut(id) {
            session.is_only_here = true;
        }
        log::line(&format!("Session {} can't be saved: {err}", id.0));
        let problem = format!("This conversation can't be saved: {err}");
        self.complain(To::Everyone, Some(id), problem);
    }

    pub(in crate::sessions::hub) fn save(&mut self, id: SessionId, record: &Record) {
        if let Err(err) = self.archive.append(id, record) {
            self.not_saved(id, &err);
        }
    }

    pub(in crate::sessions::hub) fn save_message(&mut self, id: SessionId, message: MessageId) {
        let saved = self.session_mut(id).and_then(|s| s.message_mut(message));
        if let Some((message, history)) = saved.cloned() {
            self.save(id, &Record::Message { message, history });
        }
    }
}
