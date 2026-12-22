use common::{
    Activity, Ask, AskAbout, AskId, AskReply, Concern, Permission, ServerEvent, SessionId,
};

use crate::sessions::hub::Hub;
use crate::sessions::hub::publishing::To;
use crate::sessions::session::Answered;

impl Hub {
    pub(in crate::sessions::hub) fn asked(
        &mut self,
        id: SessionId,
        about: AskAbout,
        answered: Answered,
    ) {
        self.asks += 1;
        let ask = Ask {
            id: AskId(self.asks),
            about,
        };
        let run = self.session_mut(id).and_then(|s| s.run.as_mut());
        if let Some(run) = run {
            run.asks.push((ask.clone(), answered));
            self.emit(To::Everyone, &ServerEvent::AskOpened { session: id, ask });
            self.set_activity(id, Activity::NeedsInput);
        }
    }

    pub(in crate::sessions::hub) fn reply(&mut self, id: SessionId, ask: AskId, reply: AskReply) {
        let run = self.session_mut(id).and_then(|s| s.run.as_mut());
        let Some(run) = run else {
            return;
        };
        let Some(place) = run.asks.iter().position(|(known, _)| known.id == ask) else {
            return;
        };
        let (known, answered) = run.asks.remove(place);
        let over = run.asks.is_empty();
        if reply == AskReply::AllowAlways {
            self.always_allow(id, &known.about);
        }
        let _ = answered.send(reply);
        self.emit(To::Everyone, &ServerEvent::AskClosed { session: id, ask });
        if over {
            self.set_activity(id, Activity::Working);
        }
    }

    fn always_allow(&mut self, id: SessionId, about: &AskAbout) {
        let AskAbout::Permission(Permission {
            concern: Concern::RunsCommand,
            target,
            ..
        }) = about
        else {
            return;
        };
        let workspace = self.session(id).and_then(|s| s.summary.workspace.clone());
        if let Some(workspace) = workspace {
            self.allowed.add(&workspace.folder, target);
        }
    }
}
