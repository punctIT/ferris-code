use std::io;

use common::{MessageId, SessionId};

use crate::log;
use crate::sessions::archive::Record;
use crate::sessions::hub::Hub;
use crate::sessions::hub::publishing::To;

impl Hub {
    pub(super) fn not_saved(&self, id: SessionId, err: &io::Error) {
        log::line(&format!("Session {} can't be saved: {err}", id.0));
        let problem = format!("This conversation can't be saved: {err}");
        self.complain(To::Everyone, Some(id), problem);
    }

    pub(super) fn save(&self, id: SessionId, record: &Record) {
        if let Err(err) = self.archive.append(id, record) {
            self.not_saved(id, &err);
        }
    }

    pub(super) fn save_message(&mut self, id: SessionId, message: MessageId) {
        let saved = self.session_mut(id).and_then(|s| s.message_mut(message));
        if let Some((message, history)) = saved.cloned() {
            self.save(id, &Record::Message { message, history });
        }
    }
}
