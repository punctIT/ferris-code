pub(super) mod address;
pub(super) mod own_provider;
pub(super) mod plan;
pub(super) mod saved;

use std::time::{Duration, Instant};

use agent::provider::{Abilities, Endpoint, Failure, Key, Plan, RemoteModel};
use agent::turn::Painter;
use common::{ModelInfo, OwnProvider, ProviderInfo, ProviderStatus, key_hint};

use crate::providers::Check;
use crate::providers::models::catalog::Known;
use crate::providers::provider::plan::PlanLogin;
use crate::providers::provider::saved::{SavedModel, SavedProvider};
use crate::storage::Keys;
use crate::storage::log;

const TRY_AGAIN: Duration = Duration::from_secs(30);
const LIKELY_AT_HOME: u32 = 16_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Health {
    Unknown,
    Checking,
    Good,
    Away,
    Refused,
}

pub struct Provider {
    pub known: Known,
    pub key: Option<Key>,
    pub login: Option<PlanLogin>,
    pub saved: SavedProvider,
    pub health: Health,
    pub problem: String,
    pub check: u64,
    pub next_check: Option<Instant>,
}

impl Provider {
    pub fn load(known: Known, keys: &dyn Keys, saved: SavedProvider) -> Self {
        let key = known.takes_key.then(|| read_key(keys, &known)).flatten();
        Self::new(known, key, saved)
    }

    pub fn new(known: Known, key: Option<Key>, saved: SavedProvider) -> Self {
        Self {
            known,
            key,
            login: None,
            saved,
            health: Health::Unknown,
            problem: String::new(),
            check: 0,
            next_check: None,
        }
    }

    pub fn with(self, plan: &Plan) -> Self {
        let login = self.known.plan;
        let login = login.map(|about| PlanLogin::new(plan.clone(), about));
        Self { login, ..self }
    }

    fn is_away(&self) -> bool {
        self.known.needs_key || self.saved.own.is_some() || self.login.is_some()
    }

    fn ready(&self) -> bool {
        match &self.login {
            Some(login) => login.plan.is_in(),
            None => self.key.is_some() || !self.known.needs_key,
        }
    }

    pub fn usable(&self) -> bool {
        self.saved.enabled
            && self.ready()
            && match self.health {
                Health::Refused => false,
                Health::Away => self.is_away(),
                Health::Unknown | Health::Checking | Health::Good => true,
            }
    }

    pub fn endpoint(&self) -> Endpoint {
        Endpoint {
            api: self.known.api,
            base_url: self.address().to_owned(),
            key: self.key.clone(),
            own_network: !self.known.needs_key,
        }
    }

    fn address(&self) -> &str {
        self.saved.address.as_deref().unwrap_or(&self.known.url)
    }

    pub fn window_of(&self, model: &SavedModel) -> Option<u32> {
        let told = self.saved.own.as_ref().and_then(|own| own.window);
        let likely = self.endpoint().is_at_home().then_some(LIKELY_AT_HOME);
        model.context_window.or(told).or(likely)
    }

    pub fn info(&self) -> ProviderInfo {
        ProviderInfo {
            kind: self.known.kind,
            name: self.known.name.to_string(),
            label: self.known.label.to_string(),
            needs_key: self.known.needs_key,
            takes_key: self.known.takes_key,
            key_placeholder: self.known.key_looks_like.into(),
            key_page: self.known.key_page.map(Into::into),
            usage_page: self.known.usage_page.map(Into::into),
            default_url: self.known.url.to_string(),
            enabled: self.saved.enabled,
            key_hint: self.key.as_ref().map(|key| key_hint(key.reveal())),
            base_url: self.address().to_owned(),
            own: self.saved.own.as_ref().map(|own| OwnProvider {
                speaks: own.speaks,
                models: own.models.clone(),
                window: own.window,
            }),
            plan: self.login.as_ref().map(PlanLogin::info),
            status: self.status(),
        }
    }

    fn status(&self) -> ProviderStatus {
        let explains = self.login.is_some() && self.health == Health::Refused;
        if !self.ready() && !explains {
            return ProviderStatus::NotConfigured;
        }
        match self.health {
            Health::Unknown => ProviderStatus::NotConfigured,
            Health::Checking => ProviderStatus::Checking,
            Health::Good => ProviderStatus::Connected {
                models: self.saved.models.len() as u32,
            },
            Health::Away => ProviderStatus::Unreachable(self.problem.clone()),
            Health::Refused => ProviderStatus::Failed(self.problem.clone()),
        }
    }

    pub fn shortest_name<'a>(&self, id: &'a str) -> &'a str {
        let last = last_part(id);
        let models = self.saved.models.iter();
        let same = models.filter(|model| last_part(&model.id) == last);
        if same.count() > 1 { id } else { last }
    }

    pub fn models(&self) -> impl Iterator<Item = ModelInfo> {
        let available = self.usable();
        let note = match self.health {
            _ if !self.saved.enabled => Some("Turned off"),
            _ if !self.ready() && self.login.is_some() => Some("Not signed in"),
            _ if !self.ready() => Some("No API key"),
            Health::Away if self.is_away() => Some("Can't be reached"),
            Health::Away => Some("Not running"),
            Health::Refused => Some("Needs attention"),
            Health::Unknown | Health::Checking | Health::Good => None,
        };
        self.saved.models.iter().map(move |model| {
            let name = model.name.as_deref();
            let name = name.unwrap_or_else(|| self.shortest_name(&model.id));
            let short = name.rsplit_once(": ").map_or(name, |(_, name)| name);
            let short = short.strip_prefix("Claude ").unwrap_or(short);
            let short = short.strip_suffix(".gguf").unwrap_or(short);
            ModelInfo {
                id: format!("{}/{}", self.known.slug, model.id),
                provider: self.known.kind,
                name: name.to_owned(),
                short: short.to_owned(),
                available,
                uses_tools: self.uses_tools(model),
                draws: model.draws,
                note: note.map(Into::into),
                thinking: model.thinking,
                efforts: model.efforts.clone(),
                sight: model.sight,
            }
        })
    }

    pub fn uses_tools(&self, model: &SavedModel) -> bool {
        let refuses = model.refuses_tools || model.draws;
        !refuses && Abilities::of(self.known.api, &model.id).uses_tools
    }

    pub fn painter_for(&self, model: &SavedModel) -> Option<Painter> {
        if !self.uses_tools(model) {
            return None;
        }
        let mut painters = self.saved.models.iter().filter(|m| m.draws);
        let painter = painters.find(|painter| author(&painter.id) == author(&model.id))?;
        Some(Painter {
            endpoint: self.endpoint(),
            name: painter.id.clone(),
        })
    }

    pub fn start_check(&mut self) -> Option<Check> {
        let check = self.check_again()?;
        self.health = Health::Checking;
        Some(check)
    }

    pub fn check_again(&mut self) -> Option<Check> {
        self.next_check = None;
        if !self.saved.enabled || !self.ready() {
            return None;
        }
        self.check += 1;
        Some(Check {
            kind: self.known.kind,
            number: self.check,
            endpoint: self.endpoint(),
        })
    }

    pub fn learn(&mut self, models: Vec<RemoteModel>) {
        let before = std::mem::take(&mut self.saved.models);
        let earlier = |id: &str| before.iter().find(|m| m.id == id);
        self.saved.models = models
            .into_iter()
            .map(|model| SavedModel {
                tokens_per_minute: earlier(&model.id).and_then(|m| m.tokens_per_minute),
                refuses_tools: earlier(&model.id).is_some_and(|m| m.refuses_tools),
                context_window: model
                    .context_window
                    .or_else(|| earlier(&model.id).and_then(|m| m.context_window)),
                longest_answer: model.longest_answer,
                thinking: model.thinking,
                efforts: model.efforts,
                draws: model.draws,
                sight: model.sight,
                name: model.name,
                id: model.id,
            })
            .collect();
    }

    pub fn fail(&mut self, health: Health, problem: String) {
        self.health = health;
        self.problem = problem;
        let expected = self.is_away() || self.saved.address.is_some();
        let again = health == Health::Away && expected;
        self.next_check = again.then(|| Instant::now() + TRY_AGAIN);
    }

    pub fn failed(&mut self, failure: &Failure) {
        let name = &self.known.name;
        let (health, problem) = match failure {
            Failure::Unreachable | Failure::Cut => (Health::Away, format!("Can't reach {name}")),
            Failure::Busy => (Health::Away, format!("{name} has problems right now")),
            Failure::LimitReached { .. } => (
                Health::Away,
                format!("Your {name} limit is used up for now"),
            ),
            Failure::PlanUsedUp => (
                Health::Away,
                format!("The usage limit of your {name} plan is reached"),
            ),
            Failure::SignInNeeded => (Health::Refused, "Your sign-in has ended".into()),
            Failure::KeyRejected if self.key.is_none() => {
                (Health::Refused, "It asks for an API key".into())
            }
            Failure::KeyRejected => (Health::Refused, "The key was rejected".into()),
            Failure::TooLarge { .. } | Failure::BadCall | Failure::Declined | Failure::NoTools => {
                (Health::Refused, format!("{name} gave an unexpected answer"))
            }
            Failure::Refused(why) => (Health::Refused, why.clone()),
        };
        self.fail(health, problem);
    }
}

fn author(id: &str) -> Option<&str> {
    id.split_once('/').map(|(author, _)| author)
}

fn last_part(id: &str) -> &str {
    id.rsplit('/').next().unwrap_or(id)
}

fn read_key(keys: &dyn Keys, known: &Known) -> Option<Key> {
    keys.read(&known.slug).unwrap_or_else(|err| {
        log::line(&format!("The key for {} can't be read: {err}", known.name));
        None
    })
}
