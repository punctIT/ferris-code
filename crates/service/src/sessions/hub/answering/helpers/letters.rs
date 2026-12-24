use common::{Correspondent, Letter, ServerEvent, SessionId};

use crate::sessions::archive::Record;
use crate::sessions::hub::Hub;
use crate::sessions::hub::publishing::To;

impl Hub {
    pub(in crate::sessions::hub::answering) fn letter_written(
        &mut self,
        by: SessionId,
        letter: Letter,
    ) {
        let lead = self.lead_of(by).unwrap_or(by);
        let Some(session) = self.session_mut(lead) else {
            return;
        };
        session.talk.get_or_insert_default().keep(letter.clone());
        self.save(lead, &Record::Letter(letter.clone()));
        let written = ServerEvent::LetterWritten {
            session: lead,
            letter,
        };
        self.emit(To::Everyone, &written);
    }

    pub(in crate::sessions::hub::answering) fn user_wrote_to(
        &mut self,
        helper: SessionId,
        text: &str,
    ) {
        if !self.is_helper(helper) {
            return;
        }
        let to = self.session(helper).map(|s| s.summary.title.clone());
        self.letter_written(
            helper,
            Letter {
                from: Correspondent::User,
                to: Correspondent::Agent(to.unwrap_or_default()),
                text: text.to_owned(),
            },
        );
    }
}
