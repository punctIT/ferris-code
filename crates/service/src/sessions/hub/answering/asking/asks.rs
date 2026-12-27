use agent::permission::search_with;
use agent::web::Address;
use common::{
    Activity, Ask, AskAbout, AskId, AskReply, AskedBy, Concern, Permission, ServerEvent, SessionId,
};

use crate::consent::Kind;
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
        let lead = self.lead_of(id);
        let helper = self.session(id).filter(|_| lead.is_some());
        let from = helper.map(|helper| AskedBy {
            session: id,
            title: helper.summary.title.clone(),
        });
        self.asks += 1;
        let ask = Ask {
            id: AskId(self.asks),
            about,
            from,
        };
        let lead = lead.unwrap_or(id);
        let run = self.session_mut(lead).and_then(|s| s.run.as_mut());
        if let Some(run) = run {
            run.asks.push((ask.clone(), answered));
            for session in shown_in(lead, &ask) {
                let ask = ask.clone();
                self.emit(To::Everyone, &ServerEvent::AskOpened { session, ask });
            }
            self.set_activity(id, Activity::NeedsInput);
        }
    }

    pub(in crate::sessions::hub) fn asks_of(&self, id: SessionId) -> Vec<Ask> {
        let lead = self.lead_of(id).unwrap_or(id);
        let run = self.session(lead).and_then(|s| s.run.as_ref());
        let asks = run.into_iter().flat_map(|run| &run.asks);
        let shown = asks.filter(|(ask, _)| shown_in(lead, ask).any(|session| session == id));
        shown.map(|(ask, _)| ask.clone()).collect()
    }

    pub(in crate::sessions::hub) fn reply(&mut self, id: SessionId, ask: AskId, reply: AskReply) {
        let lead = self.lead_of(id).unwrap_or(id);
        let run = self.session_mut(lead).and_then(|s| s.run.as_mut());
        let Some(run) = run else {
            return;
        };
        let Some(place) = run.asks.iter().position(|(known, _)| known.id == ask) else {
            return;
        };
        let (known, answered) = run.asks.remove(place);
        if reply == AskReply::AllowAlways {
            self.always_allow(lead, &known.about);
        }
        let mode = known.about.mode_after(&reply);
        let _ = answered.send(reply);
        if let Some(mode) = mode {
            self.change(To::Everyone, lead, |summary| {
                if let Some(choice) = &mut summary.choice {
                    choice.mode = mode;
                }
            });
        }
        self.ask_closed(lead, &known);
        let who = known.from.map_or(lead, |from| from.session);
        self.set_activity(who, Activity::Working);
    }

    pub(in crate::sessions::hub::answering) fn ask_closed(&self, lead: SessionId, ask: &Ask) {
        for session in shown_in(lead, ask) {
            let closed = ServerEvent::AskClosed {
                session,
                ask: ask.id,
            };
            self.emit(To::Everyone, &closed);
        }
    }

    pub(in crate::sessions::hub::answering) fn close_asks_from(&mut self, helper: SessionId) {
        let Some(lead) = self.lead_of(helper) else {
            return;
        };
        let run = self.session_mut(lead).and_then(|s| s.run.as_mut());
        let is_from = |ask: &Ask| ask.from.as_ref().is_some_and(|from| from.session == helper);
        let closed: Vec<_> = run
            .map(|run| run.asks.extract_if(.., |(ask, _)| is_from(ask)).collect())
            .unwrap_or_default();
        for (ask, _) in closed {
            self.ask_closed(lead, &ask);
        }
    }

    fn always_allow(&mut self, id: SessionId, about: &AskAbout) {
        let AskAbout::Permission(Permission {
            concern, target, ..
        }) = about
        else {
            return;
        };
        let Some(folder) = self.folder_of(id) else {
            return;
        };
        match concern {
            Concern::RunsCommand | Concern::LockStoppedIt => {
                self.allowed.add(&folder, Kind::Command, target);
            }
            Concern::RunsLocked => self.allowed.add(&folder, Kind::LockedCommand, target),
            Concern::RunsOnline | Concern::WantsInternet => {
                self.allowed.add(&folder, Kind::OnlineCommand, target);
            }
            Concern::UsesServer => self.allowed.add(&folder, Kind::Tool, target),
            Concern::StartsServer => self.mcp.always_allow(&folder, target),
            Concern::OpensSite => {
                if let Ok(address) = Address::read(target) {
                    let site = address.site();
                    self.allowed.add(&folder, Kind::Site, &site);
                }
            }
            Concern::SearchesWeb => {
                if let Some(engine) = self.search.engine() {
                    let search = search_with(engine.name());
                    self.allowed.add(&folder, Kind::Site, &search);
                }
            }
            Concern::OutsideFolder
            | Concern::MayHoldSecrets
            | Concern::ChangesFiles
            | Concern::OpensNearby
            | Concern::SeesPage
            | Concern::UsesPage => {}
        }
    }
}

fn shown_in(lead: SessionId, ask: &Ask) -> impl Iterator<Item = SessionId> + use<> {
    let helper = ask.from.as_ref().map(|from| from.session);
    [Some(lead), helper].into_iter().flatten()
}
