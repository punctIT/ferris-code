mod models;
mod provider;
#[cfg(test)]
mod tests;
mod usage;

use std::path::Path;
use std::sync::Arc;
use std::time::Instant;

use agent::context::Budget;
use agent::provider::{Abilities, Endpoint, Failure, Key, Plan, PlanSite, RemoteModel, Thought};
use agent::turn::{Model, Painter};
use common::{Choice, ModelInfo, ProviderInfo, ProviderKind, ProviderUpdate, Thinking};

pub use crate::providers::models::asked_for::Asked;
pub use crate::providers::models::bounds::Bounds;
pub use crate::providers::models::by_name::can_be_another;
use crate::providers::models::catalog::{KNOWN, Known};
use crate::providers::provider::plan::plan_at;
use crate::providers::provider::saved::{FILE, Saved, SavedModel};
use crate::providers::provider::{Health, Provider};
pub use crate::providers::usage::Usage;
use crate::storage::Keys;
use crate::storage::SavedFile;
use crate::storage::log;

pub struct Check {
    pub kind: ProviderKind,
    pub number: u64,
    pub endpoint: Endpoint,
}

pub struct Chosen {
    pub kind: ProviderKind,
    pub model: Model,
    pub uses_tools: bool,
    pub draws: bool,
    pub painter: Option<Painter>,
}

pub struct Providers {
    list: Vec<Provider>,
    plan: Plan,
    keys: Arc<dyn Keys>,
    file: SavedFile<Saved>,
}

impl Providers {
    pub fn load(folder: Option<&Path>, keys: Arc<dyn Keys>, plans_at: PlanSite) -> Self {
        let plan = plan_at(plans_at, keys.clone());
        let file = SavedFile::new(folder, FILE);
        let mut saved: Saved = file.read();
        let mut list: Vec<Provider> = KNOWN
            .into_iter()
            .map(|known| {
                let saved = saved.remove(&*known.slug).unwrap_or_default();
                Provider::load(known, &*keys, saved).with(&plan)
            })
            .collect();
        list.extend(saved.into_iter().filter_map(|(slug, saved)| {
            let known = Known::own(&slug, saved.own.as_ref()?);
            Some(Provider::load(known, &*keys, saved))
        }));
        Self {
            list,
            plan,
            keys,
            file,
        }
    }

    pub fn plan(&self) -> &Plan {
        &self.plan
    }

    fn get(&self, kind: ProviderKind) -> Option<&Provider> {
        self.list.iter().find(|p| p.known.kind == kind)
    }

    fn get_mut(&mut self, kind: ProviderKind) -> Option<&mut Provider> {
        self.list.iter_mut().find(|p| p.known.kind == kind)
    }

    fn save(&self) {
        let saved: Saved = self
            .list
            .iter()
            .map(|p| (p.known.slug.to_string(), p.saved.clone()))
            .collect();
        self.file.write(&saved);
    }

    pub fn infos(&self) -> Vec<ProviderInfo> {
        self.list.iter().map(Provider::info).collect()
    }

    pub fn models(&self) -> Vec<ModelInfo> {
        self.list.iter().flat_map(Provider::models).collect()
    }

    pub fn default_model(&self) -> String {
        let models = self.models();
        let favourites = self.list.iter().flat_map(|p| {
            let ids = p.known.favourites.iter();
            ids.map(|id| format!("{}/{id}", p.known.slug))
        });
        let usable = |id: &String| models.iter().any(|m| m.available && m.id == *id);
        favourites
            .into_iter()
            .find(usable)
            .or_else(|| {
                let mut usable: Vec<_> =
                    models.iter().filter(|m| m.available && !m.draws).collect();
                usable.sort_by_key(|m| !m.uses_tools);
                usable.first().map(|m| m.id.clone())
            })
            .unwrap_or_default()
    }

    pub fn connected(&self) -> u32 {
        let good = |p: &&Provider| p.saved.enabled && p.health == Health::Good;
        self.list.iter().filter(good).count() as u32
    }

    pub fn slug(&self, kind: ProviderKind) -> &str {
        self.get(kind).map_or("", |p| &p.known.slug)
    }

    pub fn name(&self, kind: ProviderKind) -> &str {
        self.get(kind).map_or("The provider", |p| &p.known.name)
    }

    pub fn short_name(&self, kind: ProviderKind, model: &str) -> Option<String> {
        let p = self.get(kind)?;
        let id = format!("{}/{model}", p.known.slug);
        let known = p.models().find(|model| model.id == id)?;
        Some(known.short)
    }

    pub fn choose(&self, id: &str, choice: &Choice) -> Option<Chosen> {
        self.list.iter().find_map(|p| {
            let id = id.strip_prefix(&*p.known.slug)?.strip_prefix('/')?;
            let model = p.saved.models.iter().find(|m| m.id == id)?;
            let limit = model.tokens_per_minute.or(p.known.first_limit);
            p.usable().then(|| Chosen {
                kind: p.known.kind,
                uses_tools: p.uses_tools(model),
                draws: model.draws,
                painter: p.painter_for(model),
                model: Model {
                    endpoint: p.endpoint(),
                    name: model.id.clone(),
                    budget: Budget::new(model.context_window, limit)
                        .with_a_picture_of(Abilities::of(p.known.api, &model.id).a_picture),
                    longest_answer: model.longest_answer,
                    thought: thought(model, choice),
                    sight: model.sight,
                },
            })
        })
    }

    pub fn learn_limit(&mut self, kind: ProviderKind, model: &str, limit: u32) {
        let Some(p) = self.get_mut(kind) else {
            return;
        };
        let known = p.saved.models.iter_mut().find(|m| m.id == model);
        if let Some(model) = known.filter(|m| m.tokens_per_minute != Some(limit)) {
            model.tokens_per_minute = Some(limit);
            self.save();
        }
    }

    pub fn learn_window(&mut self, kind: ProviderKind, model: &str, tokens: u32) {
        let models = self.get_mut(kind).map(|p| &mut p.saved.models);
        let known = models.and_then(|models| models.iter_mut().find(|m| m.id == model));
        if let Some(model) = known.filter(|m| m.context_window != Some(tokens)) {
            model.context_window = Some(tokens);
            self.save();
        }
    }

    pub fn refuses_tools(&mut self, kind: ProviderKind, model: &str) {
        let models = self.get_mut(kind).map(|p| &mut p.saved.models);
        let known = models.and_then(|models| models.iter_mut().find(|m| m.id == model));
        if let Some(model) = known {
            model.refuses_tools = true;
            self.save();
        }
    }

    pub fn update(&mut self, update: ProviderUpdate) -> Result<Option<Check>, String> {
        let Some(place) = self.list.iter().position(|p| p.known.kind == update.kind) else {
            return Ok(None);
        };
        let p = &mut self.list[place];
        let address = match &p.saved.own {
            Some(own) => provider::address::of_own(&update.base_url, own.speaks),
            None => provider::address::complete(&update.base_url, &p.known),
        };
        let address = address.filter(|address| *address != p.known.url && p.login.is_none());
        let moved = address != p.saved.address;
        let turned_on = update.enabled && !p.saved.enabled;
        p.saved.enabled = update.enabled;
        p.saved.address = address;
        let key = update.api_key.map(|key| Key::new(&key));
        let key = key.filter(|key| p.known.takes_key && !key.reveal().is_empty());
        let renewed = key.is_some();
        let mut stored = Ok(());
        if let Some(key) = key {
            stored = self.keys.save(&p.known.slug, &key);
            p.key = Some(key);
        }
        if moved || renewed {
            p.saved.models.clear();
        }
        let check = (moved || renewed || turned_on || !p.known.needs_key).then(|| p.start_check());
        self.save();
        if let Err(err) = stored {
            log::line(&format!("A key can't be stored: {err}"));
            return Err(
                "The key works now, but it couldn't be stored safely. You'll have to add it again next time."
                    .into(),
            );
        }
        Ok(check.flatten())
    }

    pub fn forget_key(&mut self, kind: ProviderKind) -> Result<Option<Check>, String> {
        let Some(place) = self.list.iter().position(|p| p.known.kind == kind) else {
            return Ok(None);
        };
        let p = &mut self.list[place];
        let forgotten = self.keys.forget(&p.known.slug);
        if let Err(err) = forgotten {
            log::line(&format!("A key can't be removed: {err}"));
            return Err("The key couldn't be removed. Try again.".into());
        }
        p.key = None;
        p.saved.models.clear();
        p.check += 1;
        p.next_check = None;
        p.health = Health::Unknown;
        let check = p.start_check();
        self.save();
        Ok(check)
    }

    pub fn check(&mut self, kind: ProviderKind) -> Option<Check> {
        self.get_mut(kind)?.start_check()
    }

    pub fn check_all(&mut self) -> Vec<Check> {
        self.list
            .iter_mut()
            .filter_map(Provider::start_check)
            .collect()
    }

    pub fn next_check(&self) -> Option<Instant> {
        self.list.iter().filter_map(|p| p.next_check).min()
    }

    pub fn due(&mut self, now: Instant) -> Vec<Check> {
        self.list
            .iter_mut()
            .filter(|p| p.next_check.is_some_and(|at| at <= now))
            .filter_map(Provider::check_again)
            .collect()
    }

    pub fn checked(
        &mut self,
        kind: ProviderKind,
        number: u64,
        result: Result<Vec<RemoteModel>, Failure>,
    ) -> bool {
        let Some(p) = self.get_mut(kind).filter(|p| p.check == number) else {
            return false;
        };
        match p.with_typed(result) {
            Ok(models) if models.is_empty() => {
                p.saved.models.clear();
                p.fail(Health::Refused, "It has no models you can talk to".into());
            }
            Ok(models) => {
                p.learn(models);
                p.health = Health::Good;
                self.save();
            }
            Err(failure) => p.failed(&failure),
        }
        true
    }

    pub fn answered(&mut self, kind: ProviderKind) -> bool {
        let away = self.get_mut(kind).filter(|p| p.health == Health::Away);
        let Some(p) = away else {
            return false;
        };
        p.health = Health::Good;
        p.next_check = None;
        true
    }
}

fn thought(model: &SavedModel, choice: &Choice) -> Option<Thought> {
    match choice.effort_of(model.thinking, &model.efforts) {
        Some(effort) => Some(Thought::At(effort)),
        None if model.thinking != Thinking::Optional => None,
        None if choice.thinking => Some(Thought::Usual),
        None => Some(Thought::Off),
    }
}
