use agent::subagent::Errand;
use agent::turn::Model;
use common::{Choice, HowToAnswer, SessionId};

use crate::providers::{Asked, Chosen, can_be_another};
use crate::sessions::hub::Hub;
use crate::sessions::session::RunsOn;
use crate::sessions::session::wording;

const LONGEST_LIST: usize = 1000;

pub(super) struct Engine {
    pub runs_on: RunsOn,
    pub other: Option<Model>,
}

impl Engine {
    fn of(chosen: Chosen, how: HowToAnswer) -> Self {
        let runs_on = RunsOn {
            provider: chosen.kind,
            model: chosen.model.name.clone(),
            most_tokens: chosen.model.budget.most,
            how,
        };
        Self {
            runs_on,
            other: Some(chosen.model),
        }
    }
}

impl From<RunsOn> for Engine {
    fn from(runs_on: RunsOn) -> Self {
        Self {
            runs_on,
            other: None,
        }
    }
}

impl Hub {
    pub(super) fn engine_for(&self, id: SessionId, errand: &Errand) -> Result<Engine, String> {
        let run = self.session(id).and_then(|s| s.run.as_ref());
        let run = run.ok_or(wording::NOT_STARTED)?;
        let mut how = run.how.clone();
        if errand.effort.is_some() {
            how.choice.thinking = true;
            how.choice.effort = errand.effort;
        }
        let own = RunsOn {
            provider: run.provider,
            model: run.model.clone(),
            most_tokens: run.most_tokens,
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
            (None, None, None) if errand.effort.is_none() => return Ok(own.into()),
            (None, None, None) => own.how.choice.model.clone(),
            (None, None, Some(written)) => match self.providers.named(written) {
                Some(model) => model,
                None if can_be_another(written) => return Ok(own.into()),
                None => return Err(wording::no_model_of_its_own(written)),
            },
        };
        let chosen = self.providers.choose(&wanted, &own.how.choice);
        let chosen = chosen.filter(|chosen| chosen.uses_tools);
        let chosen = chosen.ok_or(wording::NO_MODEL_FOR_AGENTS)?;
        let is_the_same = chosen.kind == own.provider && chosen.model.name == own.model;
        if is_the_same && errand.effort.is_none() {
            return Ok(own.into());
        }
        let mut how = own.how;
        how.choice.model = wanted;
        Ok(Engine::of(chosen, how))
    }

    pub(super) fn engine_again(
        &self,
        lead: SessionId,
        helper: SessionId,
    ) -> Result<Engine, String> {
        let run = self.session(lead).and_then(|s| s.run.as_ref());
        let mut how = run.ok_or(wording::NOT_STARTED)?.how.clone();
        let kept = self.session(helper).and_then(|s| s.summary.choice.clone());
        if let Some(kept) = kept {
            how.choice = Choice {
                mode: how.choice.mode,
                ..kept
            };
        }
        let chosen = self.providers.choose(&how.choice.model, &how.choice);
        let chosen = chosen.filter(|chosen| chosen.uses_tools);
        let chosen = chosen.ok_or(wording::NO_MODEL_FOR_AGENTS)?;
        Ok(Engine::of(chosen, how))
    }
}
