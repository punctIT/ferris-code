use std::sync::Arc;
use std::time::Instant;

use agent::provider::ChatMessage;
use agent::subagent::Errand;
use agent::turn::Model;
use common::{
    Activity, Block, HowToAnswer, ProviderKind, Role, ServerEvent, SessionId, Subagent,
    SubagentState,
};
use tokio::sync::{Notify, oneshot};

use crate::providers::{Asked, can_be_another};
use crate::sessions::archive::Talk;
use crate::sessions::hub::Hub;
use crate::sessions::hub::answering::Job;
use crate::sessions::hub::answering::work::{Desk, Hired};
use crate::sessions::hub::publishing::To;
use crate::sessions::session::{Run, Session};
use crate::sessions::wording;

const LONGEST_LIST: usize = 1000;

struct Engine {
    provider: ProviderKind,
    name: String,
    most_tokens: u32,
    how: HowToAnswer,
    other: Option<Model>,
}

impl Hub {
    pub(in crate::sessions::hub) fn helper_wanted(
        &mut self,
        id: SessionId,
        errand: Errand,
        ready: oneshot::Sender<Hired>,
    ) {
        let engine = match self.engine_for(id, &errand) {
            Ok(engine) => engine,
            Err(why) => {
                let _ = ready.send(Err(why));
                return;
            }
        };
        let model = engine.other.clone();
        let shown = model.as_ref();
        let shown = shown.and_then(|m| self.providers.short_name(engine.provider, &m.name));
        let Some(helper) = self.new_helper(id, &errand, engine) else {
            return;
        };
        let history = vec![ChatMessage::user(&errand.task)];
        let blocks = vec![Block::Text(errand.task)];
        if let Some(message) = self.add_message(helper, Role::User, blocks, history) {
            self.save_message(helper, message);
        }
        self.add_block(
            id,
            Block::Agent(Subagent {
                session: helper,
                kind: errand.kind,
                title: errand.title,
                model: shown,
                state: SubagentState::Queued,
                doing: None,
                steps: 0,
                seconds: 0,
            }),
        );
        self.settle(id);
        let run = self.session(helper).and_then(|s| s.run.as_ref());
        let desk = run.map(|run| Desk {
            session: helper,
            run: run.number,
            job: run.job,
            model,
            tell: self.tell.clone(),
            stop: run.stop.clone(),
        });
        self.set_activity(helper, Activity::Queued);
        if desk.is_none_or(|desk| ready.send(Ok(desk)).is_err()) {
            self.interrupt(helper);
        }
    }

    fn engine_for(&self, id: SessionId, errand: &Errand) -> Result<Engine, String> {
        let run = self.session(id).and_then(|s| s.run.as_ref());
        let run = run.ok_or(wording::NOT_STARTED)?;
        let mut how = run.how.clone();
        if errand.effort.is_some() {
            how.choice.thinking = true;
            how.choice.effort = errand.effort;
        }
        let own = Engine {
            provider: run.provider,
            name: run.model.clone(),
            most_tokens: run.most_tokens,
            other: None,
            how,
        };
        let of_kind = own.how.agents.of(&errand.kind);
        let wanted = match (&errand.asked_model, of_kind, &errand.model) {
            (Some(asked), _, _) => match self.providers.asked_for(asked) {
                Asked::One(model) => model,
                Asked::Several(fitting) => return Err(wording::several_models(asked, &fitting)),
                Asked::Nothing => {
                    let known = self.providers.for_agents(LONGEST_LIST);
                    return Err(wording::no_such_model(asked, known.as_deref()));
                }
            },
            (None, Some(chosen), _) => chosen.to_owned(),
            (None, None, None) if errand.effort.is_none() => return Ok(own),
            (None, None, None) => own.how.choice.model.clone(),
            (None, None, Some(written)) => match self.providers.named(written) {
                Some(model) => model,
                None if can_be_another(written) => return Ok(own),
                None => return Err(wording::no_model_of_its_own(written)),
            },
        };
        let chosen = self.providers.choose(&wanted, &own.how.choice);
        let chosen = chosen.filter(|chosen| chosen.uses_tools);
        let chosen = chosen.ok_or(wording::NO_MODEL_FOR_AGENTS)?;
        let is_the_same = chosen.kind == own.provider && chosen.model.name == own.name;
        if is_the_same && errand.effort.is_none() {
            return Ok(own);
        }
        Ok(Engine {
            provider: chosen.kind,
            name: chosen.model.name.clone(),
            most_tokens: chosen.model.budget.most,
            other: Some(chosen.model),
            how: own.how,
        })
    }

    fn new_helper(&mut self, id: SessionId, errand: &Errand, engine: Engine) -> Option<SessionId> {
        let lead = self.session(id)?;
        let run = Run {
            number: self.runs + 1,
            job: Job::Answer,
            provider: engine.provider,
            model: engine.name,
            most_tokens: engine.most_tokens,
            how: engine.how,
            message: None,
            history: Vec::new(),
            unsaid: String::new(),
            settled: 0,
            tool: None,
            asks: Vec::new(),
            look: None,
            task: None,
            stop: Arc::new(Notify::new()),
            began: None,
        };
        let kit = lead.kit.clone();
        let mut header = lead.header();
        header.title.clone_from(&errand.title);
        header.pinned = false;
        header.parent = Some(id);
        header.choice = None;
        self.runs += 1;
        let (helper, saved) = self.archive.create(&header);
        let mut session = Session::new(helper, header, Some(Talk::default()));
        session.kit = kit;
        session.run = Some(run);
        self.sessions.push(session);
        self.emit(To::Everyone, &ServerEvent::Sessions(self.summaries()));
        if let Err(err) = saved {
            self.not_saved(helper, &err);
        }
        Some(helper)
    }

    pub(in crate::sessions::hub) fn helper_began(&mut self, id: SessionId) {
        if let Some(run) = self.session_mut(id).and_then(|s| s.run.as_mut()) {
            run.began = Some(Instant::now());
            self.set_activity(id, Activity::Thinking);
        }
    }

    pub(in crate::sessions::hub) fn lead_of(&self, id: SessionId) -> Option<SessionId> {
        self.session(id)?.summary.parent
    }

    pub(in crate::sessions::hub) fn helpers_of(&self, id: SessionId) -> Vec<SessionId> {
        let helpers = self.sessions.iter();
        let helpers = helpers.filter(|s| s.summary.parent == Some(id));
        helpers.map(|s| s.summary.id).collect()
    }

    pub(in crate::sessions::hub) fn is_helper(&self, id: SessionId) -> bool {
        self.lead_of(id).is_some()
    }

    pub(super) fn change_card(&mut self, helper: SessionId, change: impl FnOnce(&mut Subagent)) {
        let Some(lead) = self.lead_of(helper) else {
            return;
        };
        let answer = self.session_mut(lead).and_then(|s| s.answer_mut());
        let blocks = answer.map_or(&[][..], |message| &message.blocks);
        let found = blocks.iter().enumerate().rev().find_map(|(i, block)| {
            let Block::Agent(agent) = block else {
                return None;
            };
            (agent.session == helper).then(|| (i, agent.clone()))
        });
        if let Some((index, mut agent)) = found {
            change(&mut agent);
            self.replace_block(lead, index, Block::Agent(agent));
        }
    }

    pub(super) fn helper_ended(
        &mut self,
        id: SessionId,
        began: Option<Instant>,
        how: SubagentState,
    ) {
        let seconds = began.map_or(0, |began| began.elapsed().as_secs());
        self.change_card(id, |agent| {
            agent.state = how;
            agent.doing = None;
            agent.seconds = u32::try_from(seconds).unwrap_or(u32::MAX);
        });
    }

    pub(in crate::sessions::hub) fn helper_is_now(&mut self, id: SessionId, activity: Activity) {
        let state = match activity {
            Activity::Idle | Activity::Done => None,
            Activity::Queued => Some(SubagentState::Queued),
            Activity::NeedsInput => Some(SubagentState::NeedsInput),
            _ => Some(SubagentState::Working),
        };
        if let Some(state) = state {
            self.change_card(id, |agent| agent.state = state);
        }
        if let Some(lead) = self.lead_of(id)
            && self.is_running(lead)
        {
            self.set_activity(lead, self.activity_of_lead(lead));
        }
    }

    fn activity_of_lead(&self, lead: SessionId) -> Activity {
        let asks = self.session(lead).and_then(|s| s.run.as_ref());
        if asks.is_some_and(|run| !run.asks.is_empty()) {
            return Activity::NeedsInput;
        }
        let crew = self.sessions.iter();
        let crew = crew.filter(|s| s.summary.parent == Some(lead) && s.run.is_some());
        let crew: Vec<Activity> = crew.map(|s| s.summary.activity).collect();
        let mut working = crew.iter().filter(|now| **now != Activity::Queued);
        let stuck =
            |now: &&Activity| matches!(now, Activity::Offline | Activity::LimitReached { .. });
        match working.next().filter(stuck) {
            Some(first) if working.all(|now| stuck(&now)) => *first,
            _ => Activity::Working,
        }
    }
}
