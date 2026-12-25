use agent::subagent::{Errand, OtherModels};
use agent::turn::Model;
use common::{AllowedModels, Choice, HowToAnswer, ProviderKind, SessionId};

use crate::providers::{Asked, Bounds, Chosen, can_be_another};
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
    pub(in crate::sessions::hub::answering) fn bounds_for(
        &self,
        provider: ProviderKind,
        model: &str,
    ) -> Bounds {
        Bounds {
            allowed: self.agent_models.allowed(),
            provider,
            model: model.to_owned(),
        }
    }

    pub(in crate::sessions::hub::answering) fn models_for_agents(
        &self,
        room: usize,
        bounds: &Bounds,
    ) -> OtherModels {
        if let Some(models) = self.providers.for_agents(room, bounds) {
            return OtherModels::These(models);
        }
        let open = Bounds {
            allowed: AllowedModels::AnyModel,
            provider: bounds.provider,
            model: bounds.model.clone(),
        };
        match self.providers.for_agents(room, &open) {
            Some(_) => OtherModels::Locked,
            None => OtherModels::None,
        }
    }

    pub(super) fn engine_for(&self, id: SessionId, errand: &Errand) -> Result<Engine, String> {
        let mut own = self.engine_of(id)?;
        let bounds = self.bounds_for(own.provider, &own.model);
        if errand.effort.is_some() {
            own.how.choice.thinking = true;
            own.how.choice.effort = errand.effort;
        }
        let of_kind = own.how.agents.of(&errand.kind);
        let of_kind = of_kind.filter(|chosen| self.providers.is_within(chosen, &bounds));
        let written = errand.model.as_ref();
        let wanted = match (&errand.asked_model, of_kind, written) {
            (Some(asked), _, _) => self.model_asked_for(asked, &bounds)?,
            (None, Some(chosen), _) => chosen.to_owned(),
            (None, None, None) => own.how.choice.model.clone(),
            (None, None, Some(written)) => match self.providers.named(written, &bounds) {
                Some(model) => model,
                None if bounds.are_closed() || can_be_another(written) => {
                    own.how.choice.model.clone()
                }
                None => return Err(wording::no_model_of_its_own(written)),
            },
        };
        if wanted == own.how.choice.model && errand.effort.is_none() {
            return Ok(own.into());
        }
        let how = HowToAnswer {
            choice: Choice {
                model: wanted,
                ..own.how.choice
            },
            ..own.how
        };
        self.engine_on(how, &bounds)
    }

    fn model_asked_for(&self, asked: &str, bounds: &Bounds) -> Result<String, String> {
        match self.providers.asked_for(asked, bounds) {
            Asked::One(model) => Ok(model),
            Asked::Several(fitting) => Err(wording::several_models(asked, &fitting)),
            Asked::Nothing => {
                let known = self.providers.for_agents(LONGEST_LIST, bounds);
                Err(match bounds.allowed {
                    AllowedModels::AnyModel => wording::no_such_model(asked, known.as_deref()),
                    allowed => wording::model_not_allowed(asked, allowed, known.as_deref()),
                })
            }
        }
    }

    pub(super) fn engine_again(
        &self,
        lead: SessionId,
        helper: SessionId,
    ) -> Result<Engine, String> {
        let own = self.engine_of(lead)?;
        let bounds = self.bounds_for(own.provider, &own.model);
        let mut how = own.how;
        let kept = self.session(helper).and_then(|s| s.summary.choice.clone());
        if let Some(kept) = kept.filter(|kept| self.providers.is_within(&kept.model, &bounds)) {
            how.choice = Choice {
                mode: how.choice.mode,
                ..kept
            };
        }
        self.engine_on(how, &bounds)
    }

    fn engine_of(&self, id: SessionId) -> Result<RunsOn, String> {
        let run = self.session(id).and_then(|s| s.run.as_ref());
        let run = run.ok_or(wording::NOT_STARTED)?;
        Ok(RunsOn {
            provider: run.provider,
            model: run.model.clone(),
            most_tokens: run.most_tokens,
            how: run.how.clone(),
        })
    }

    fn engine_on(&self, how: HowToAnswer, bounds: &Bounds) -> Result<Engine, String> {
        let chosen = self.providers.choose(&how.choice.model, &how.choice);
        let chosen = chosen.filter(|chosen| chosen.uses_tools);
        let chosen = chosen.filter(|chosen| bounds.has(chosen.kind, &chosen.model.name));
        let chosen = chosen.ok_or(wording::NO_MODEL_FOR_AGENTS)?;
        Ok(Engine::of(chosen, how))
    }
}
