use common::{Correspondent, HowToAnswer, Letter, ServerEvent, SessionId};

use crate::server::ClientId;
use crate::sessions::hub::Hub;
use crate::sessions::hub::answering::Asked;
use crate::sessions::hub::publishing::To;
use crate::sessions::session::archive::Record;

impl Hub {
    pub(in crate::sessions::hub) fn tell_team(
        &mut self,
        app: ClientId,
        lead: SessionId,
        to: Option<SessionId>,
        text: &str,
        how: &HowToAnswer,
    ) {
        let asked = Asked::new(text);
        if asked.is_empty() || self.is_helper(lead) || !self.load(app, lead) {
            return;
        }
        let mut readers = self.helpers_of(lead);
        readers.retain(|helper| match to {
            Some(to) => *helper == to,
            None => self.session(*helper).is_some_and(|s| s.run.is_some()),
        });
        let to = match (to, &readers[..]) {
            (_, []) => Correspondent::Main,
            (Some(helper), _) => Correspondent::Agent(self.title_of(helper)),
            (None, _) => Correspondent::Everyone,
        };
        let letter = Letter {
            from: Correspondent::User,
            to,
            text: asked.text.clone(),
        };
        self.letter_written(lead, letter);
        if readers.is_empty() {
            self.prompt(app, lead, asked, how);
            return;
        }
        for helper in readers {
            self.wait_in_line(helper, Asked::new(text), how, true);
            self.call_helper(helper);
        }
    }

    fn title_of(&self, helper: SessionId) -> String {
        let title = self.session(helper).map(|s| s.summary.title.clone());
        title.unwrap_or_default()
    }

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
        let to = self.title_of(helper);
        self.letter_written(
            helper,
            Letter {
                from: Correspondent::User,
                to: Correspondent::Agent(to),
                text: text.to_owned(),
            },
        );
    }
}
