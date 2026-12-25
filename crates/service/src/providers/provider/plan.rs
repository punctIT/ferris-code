use std::sync::Arc;

use agent::provider::{Failure, Plan, PlanSite};
use common::{PlanInfo, PlanState, ProviderKind};
use tokio::task::AbortHandle;

use crate::providers::provider::{Health, Provider};
use crate::providers::{Check, Providers};
use crate::storage::{Keys, SafePasses};

pub struct PlanLogin {
    pub plan: Plan,
    about: &'static str,
    visit: Option<AbortHandle>,
}

pub fn plan_at(site: PlanSite, keys: Arc<dyn Keys>) -> Plan {
    let place = |name: &str| format!("plan-sign-in/{name}");
    Plan::new(site, Arc::new(SafePasses::new(keys, place)))
}

impl PlanLogin {
    pub fn new(plan: Plan, about: &'static str) -> Self {
        Self {
            plan,
            about,
            visit: None,
        }
    }

    pub fn info(&self) -> PlanInfo {
        PlanInfo {
            about: self.about.into(),
            state: self.state(),
        }
    }

    fn state(&self) -> PlanState {
        if self.visit.is_some() {
            PlanState::SigningIn
        } else if self.plan.is_in() {
            PlanState::In {
                who: self.plan.who(),
            }
        } else {
            PlanState::Out
        }
    }

    fn end_the_visit(&mut self) -> bool {
        let visit = self.visit.take();
        visit.inspect(AbortHandle::abort).is_some()
    }
}

impl Provider {
    fn start_again(&mut self) {
        self.saved.models.clear();
        self.check += 1;
        self.next_check = None;
        self.health = Health::Unknown;
    }
}

impl Providers {
    pub fn plan_to_enter(&self, kind: ProviderKind) -> Option<Plan> {
        let login = self.get(kind)?.login.as_ref()?;
        let out = login.state() == PlanState::Out;
        out.then(|| login.plan.clone())
    }

    pub fn visit_began(&mut self, kind: ProviderKind, visit: AbortHandle) {
        let Some(p) = self.get_mut(kind) else {
            return;
        };
        p.health = Health::Unknown;
        if let Some(login) = &mut p.login {
            login.visit = Some(visit);
        }
    }

    pub fn give_up_the_visit(&mut self, kind: ProviderKind) {
        if let Some(login) = self.get_mut(kind).and_then(|p| p.login.as_mut()) {
            login.end_the_visit();
        }
    }

    pub fn visit_ended(&mut self, kind: ProviderKind, visit: Result<(), String>) -> Option<Check> {
        let p = self.get_mut(kind)?;
        let waited = p.login.as_mut()?.end_the_visit();
        match visit {
            Ok(()) => {
                p.saved.enabled = true;
                p.start_again();
                let check = p.start_check();
                self.save();
                check
            }
            Err(why) => {
                if waited {
                    p.fail(Health::Refused, why);
                }
                None
            }
        }
    }

    pub fn plan_to_leave(&mut self, kind: ProviderKind) -> Option<Plan> {
        let p = self.get_mut(kind)?;
        let login = p.login.as_mut()?;
        login.end_the_visit();
        let plan = login.plan.clone();
        p.start_again();
        self.save();
        Some(plan)
    }

    pub fn rejected(&mut self, kind: ProviderKind, failure: &Failure) {
        if let Some(p) = self.get_mut(kind) {
            p.failed(failure);
        }
    }
}
