use agent::subagent::Former;
use common::{Activity, HowToAnswer, SessionId, SubagentState};
use tokio::sync::oneshot;

use crate::sessions::hub::Hub;
use crate::sessions::hub::answering::subagents::engine::Engine;
use crate::sessions::hub::answering::working::CalledBack;
use crate::sessions::hub::answering::{Asked, Begun, Job};
use crate::sessions::hub::publishing::To;
use crate::sessions::session::{RunsOn, wording};

impl Hub {
    pub(in crate::sessions::hub::answering) fn tell_helper(
        &mut self,
        id: SessionId,
        asked: Asked,
        how: &HowToAnswer,
    ) {
        self.wait_in_line(id, asked, how, false);
        self.call_helper(id);
    }

    pub(in crate::sessions::hub::answering) fn call_helper(&mut self, id: SessionId) {
        let session = self.session(id).filter(|s| s.run.is_none());
        let waits = session.and_then(|s| Some((s.summary.title.clone(), s.waiting.first()?)));
        let Some((title, mut how)) = waits.map(|(title, first)| (title, first.how.clone())) else {
            return;
        };
        let Some(lead) = self.lead_of(id) else {
            return;
        };
        if !self.is_running(lead) {
            let choice = self.session(lead).and_then(|s| s.summary.choice.clone());
            if let Some(choice) = choice {
                how.choice = choice;
            }
            self.begin(lead, &how, Begun::default(), Job::Assist);
        }
        let run = self.session(lead).and_then(|s| s.run.as_ref());
        if let Some(run) = run.filter(|run| matches!(run.job, Job::Answer | Job::Assist)) {
            let _ = run.calls.send(title);
        }
    }

    pub(in crate::sessions::hub::answering) fn call_waiting_helpers(&mut self, lead: SessionId) {
        let mut waiting = self.helpers_of(lead);
        waiting.retain(|helper| {
            let waits = self.session(*helper).is_some_and(|s| !s.waiting.is_empty());
            let card = self.session(lead).and_then(|s| s.card_of(*helper));
            waits && card.is_some_and(|(_, _, card)| card.state == SubagentState::Done)
        });
        for helper in waiting {
            self.call_helper(helper);
        }
    }

    pub(in crate::sessions::hub) fn helper_called(
        &mut self,
        lead: SessionId,
        title: &str,
        ready: oneshot::Sender<CalledBack>,
    ) {
        let called = self.called_back(lead, title);
        let helper = called.as_ref().ok().map(|former| former.helper.session);
        if ready.send(called).is_err()
            && let Some(helper) = helper
        {
            self.interrupt(helper);
        }
    }

    fn called_back(&mut self, lead: SessionId, title: &str) -> CalledBack {
        let mut named = self.helpers_of(lead);
        named.retain(|helper| {
            let session = self.session(*helper);
            session.is_some_and(|s| s.run.is_none() && s.summary.title == title)
        });
        let waits = |helper: &SessionId| self.session(*helper).map(|s| !s.waiting.is_empty());
        let helper = named
            .into_iter()
            .max_by_key(|helper| (waits(helper), *helper));
        let helper = helper.ok_or(wording::GONE)?;
        let ready = self.comes_back(lead, helper);
        if ready.is_err() {
            self.nobody_listens(helper);
            self.card_ends(helper, SubagentState::Failed, 0);
        }
        ready
    }

    fn comes_back(&mut self, lead: SessionId, helper: SessionId) -> CalledBack {
        self.read_talk(helper)?;
        let card = self.session(lead).and_then(|s| s.card_of(helper));
        let (_, _, card) = card.ok_or(wording::GONE)?;
        let Engine { runs_on, other } = match self.engine_again(lead, helper) {
            Ok(engine) => engine,
            Err(why) => {
                self.explain(helper, None, wording::other_model());
                return Err(why);
            }
        };
        self.now_runs_on(lead, helper, &runs_on);
        let desk = self.sit_down(helper, runs_on, other).ok_or(wording::GONE)?;
        let history = self.session(helper).map(|s| s.history());
        self.set_activity(helper, Activity::Queued);
        Ok(Former {
            helper: desk,
            kind: card.kind,
            history: history.unwrap_or_default(),
        })
    }

    fn now_runs_on(&mut self, lead: SessionId, helper: SessionId, runs_on: &RunsOn) {
        let choice = &runs_on.how.choice;
        let before = self.session(helper).and_then(|s| s.summary.choice.as_ref());
        if before.is_some_and(|before| before.model == choice.model) {
            return;
        }
        let of_lead = self.session(lead).and_then(|s| s.run.as_ref());
        let is_the_same = of_lead
            .is_some_and(|run| run.provider == runs_on.provider && run.model == runs_on.model);
        let shown = match is_the_same {
            true => None,
            false => self.providers.short_name(runs_on.provider, &runs_on.model),
        };
        let _ = self.change_card(helper, |card| card.model = shown);
        self.change(To::Everyone, helper, |summary| {
            summary.choice = Some(choice.clone());
        });
    }
}
