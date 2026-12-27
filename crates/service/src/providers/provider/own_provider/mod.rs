#[cfg(test)]
mod tests;

use agent::provider::{Failure, Key, RemoteModel};
use common::{ProviderDraft, ProviderKind};

use crate::providers::models::catalog::{Known, number_of};
use crate::providers::provider::Provider;
use crate::providers::provider::address;
use crate::providers::provider::saved::{SavedOwn, SavedProvider};
use crate::providers::{Check, Providers};
use crate::storage::log;

const LONGEST_NAME: usize = 40;
const NO_LIST: &str =
    "It doesn't list its models. Check the address, or write the models yourself.";

impl Providers {
    pub fn save_own(
        &mut self,
        draft: ProviderDraft,
    ) -> Result<(ProviderKind, Option<Check>), String> {
        let name: String = draft.name.trim().chars().take(LONGEST_NAME).collect();
        if name.is_empty() {
            return Err("Give it a name.".into());
        }
        let place = match draft.instead_of {
            Some(kind) => Some(self.place_of_own(kind).ok_or("This provider is gone.")?),
            None => None,
        };
        let mut others = self.list.iter().enumerate();
        let same = |known: &Known| known.name.to_lowercase() == name.to_lowercase();
        if others.any(|(at, p)| Some(at) != place && same(&p.known)) {
            return Err(format!("There is already a provider named {name}."));
        }
        let speaks = draft.own.speaks;
        let Some(address) = address::of_own(&draft.base_url, speaks) else {
            return Err("Write its address.".into());
        };
        let slug = match place {
            Some(place) => self.list[place].known.slug.clone().into_owned(),
            None => self.free_slug(&name),
        };
        let own = SavedOwn {
            name,
            speaks,
            models: tidy(draft.own.models),
            window: draft.own.window,
        };
        let before = place.map(|place| &self.list[place]);
        let typed = draft.api_key.map(|key| Key::new(&key));
        let typed = typed.filter(|key| !key.reveal().is_empty());
        let as_before = before.filter(|p| {
            let saved = p.saved.own.as_ref();
            let same_place = p.saved.address.as_deref() == Some(address.as_str());
            typed.is_none() && same_place && saved.is_some_and(|o| o.speaks == speaks)
        });
        let mut models = as_before.map_or_else(Vec::new, |p| p.saved.models.clone());
        let told_before = before.and_then(|p| p.saved.own.as_ref()?.window);
        if own.window != told_before {
            models.iter_mut().for_each(|m| m.context_window = None);
        }
        let known = Known::own(&slug, &own);
        let saved = SavedProvider {
            enabled: true,
            address: Some(address),
            models,
            own: Some(own),
        };
        let key = typed.clone().or_else(|| before.and_then(|p| p.key.clone()));
        let mut provider = Provider::new(known, key, saved);
        provider.check = before.map_or(0, |p| p.check);
        if let Err(Failure::Refused(why)) = provider.endpoint().check() {
            return Err(why);
        }
        if let Some(key) = typed
            && let Err(err) = self.keys.save(&slug, &key)
        {
            log::line(&format!("A key can't be stored: {err}"));
            return Err("The key couldn't be stored safely. Try again.".into());
        }
        let kind = provider.known.kind;
        let check = provider.start_check();
        match place {
            Some(place) => self.list[place] = provider,
            None => self.list.push(provider),
        }
        self.save();
        Ok((kind, check))
    }

    pub fn remove_own(&mut self, kind: ProviderKind) -> Result<(), String> {
        let Some(place) = self.place_of_own(kind) else {
            return Ok(());
        };
        if let Err(err) = self.keys.forget(&self.list[place].known.slug) {
            log::line(&format!("A key can't be removed: {err}"));
            return Err("Its key couldn't be removed. Try again.".into());
        }
        self.list.remove(place);
        self.save();
        Ok(())
    }

    fn place_of_own(&self, kind: ProviderKind) -> Option<usize> {
        let is_it = |p: &Provider| p.known.kind == kind && p.saved.own.is_some();
        self.list.iter().position(is_it)
    }

    fn free_slug(&self, name: &str) -> String {
        let plain = slug(name);
        let taken = |slug: &str| {
            let kind = ProviderKind::Own(number_of(slug));
            self.list.iter().any(|p| p.known.kind == kind)
        };
        let mut found = plain.clone();
        let mut number = 2;
        while taken(&found) {
            found = format!("{plain}-{number}");
            number += 1;
        }
        found
    }
}

impl Provider {
    pub fn with_typed(
        &self,
        listed: Result<Vec<RemoteModel>, Failure>,
    ) -> Result<Vec<RemoteModel>, Failure> {
        let Some(own) = &self.saved.own else {
            return listed;
        };
        let lists_none = match &listed {
            Ok(models) => models.is_empty(),
            Err(failure) => is_about_the_list(failure),
        };
        if own.models.is_empty() {
            return match lists_none {
                true => Err(Failure::Refused(NO_LIST.into())),
                false => listed,
            };
        }
        let listed = if lists_none { Vec::new() } else { listed? };
        let model = |id: &String| {
            let known = listed.iter().find(|model| model.id == *id);
            known.cloned().unwrap_or_else(|| RemoteModel::named(id))
        };
        Ok(own.models.iter().map(model).collect())
    }
}

fn is_about_the_list(failure: &Failure) -> bool {
    match failure {
        Failure::Refused(_)
        | Failure::TooLarge { .. }
        | Failure::BadCall
        | Failure::Declined
        | Failure::NoTools => true,
        Failure::Unreachable
        | Failure::Cut
        | Failure::Busy
        | Failure::KeyRejected
        | Failure::SignInNeeded
        | Failure::PlanUsedUp
        | Failure::LimitReached { .. } => false,
    }
}

fn tidy(typed: Vec<String>) -> Vec<String> {
    let mut models: Vec<String> = Vec::new();
    for model in typed {
        let model = model.trim();
        if !model.is_empty() && !models.iter().any(|known| known == model) {
            models.push(model.to_owned());
        }
    }
    models
}

fn slug(name: &str) -> String {
    let name = name.to_lowercase();
    let words = name.split(|c: char| !c.is_ascii_alphanumeric());
    let words: Vec<&str> = words.filter(|word| !word.is_empty()).collect();
    format!("own-{}", words.join("-"))
}
