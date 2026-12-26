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
        };
        let before = place.map(|place| &self.list[place]);
        let typed = draft.api_key.map(|key| Key::new(&key));
        let typed = typed.filter(|key| !key.reveal().is_empty());
        let as_before = before.filter(|p| {
            let saved = p.saved.own.as_ref();
            let same_place = p.saved.address.as_deref() == Some(address.as_str());
            typed.is_none() && same_place && saved.is_some_and(|o| o.speaks == speaks)
        });
        let known = Known::own(&slug, &own);
        let saved = SavedProvider {
            enabled: true,
            address: Some(address),
            models: as_before.map_or_else(Vec::new, |p| p.saved.models.clone()),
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
        | Failure::TooLarge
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

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use common::{Choice, OwnProvider, ProviderStatus, Speaks};

    use super::*;
    use crate::storage::{Keys, MemoryKeys};
    use agent::fake::TestFolder;
    use agent::provider::PlanSite;

    fn draft(name: &str, address: &str) -> ProviderDraft {
        ProviderDraft {
            instead_of: None,
            name: name.into(),
            base_url: address.into(),
            api_key: None,
            own: OwnProvider::default(),
        }
    }

    fn status(providers: &Providers, kind: ProviderKind) -> ProviderStatus {
        let infos = providers.infos().into_iter();
        let mut of_it = infos.filter(|info| info.kind == kind);
        of_it.next().unwrap().status
    }

    #[test]
    fn it_is_kept_with_its_key_and_can_be_changed_and_removed() {
        let folder = TestFolder::new("own-provider");
        let keys = MemoryKeys::default();
        let load = || {
            Providers::load(
                Some(folder.path()),
                Arc::new(keys.clone()),
                PlanSite::default(),
            )
        };
        let mut providers = load();
        let usual = providers.infos().len();
        let mut wanted = draft(" My Server ", "ai.example.com");
        wanted.api_key = Some("sk-1".into());
        let (kind, check) = providers.save_own(wanted).unwrap();
        let check = check.unwrap();
        assert_eq!(check.endpoint.base_url, "https://ai.example.com/v1");
        assert_eq!(check.endpoint.key.unwrap().reveal(), "sk-1");
        let found = Ok(vec![RemoteModel::named("big")]);
        assert!(providers.checked(kind, check.number, found));
        let models = providers.models();
        assert_eq!(
            (models.len(), models[0].id.as_str()),
            (1, "own-my-server/big")
        );
        let written = std::fs::read_to_string(folder.path().join("providers.toml")).unwrap();
        assert!(written.contains("My Server") && !written.contains("sk-1"));

        let mut providers = load();
        let info = providers.infos().pop().unwrap();
        assert_eq!((info.kind, info.name.as_str()), (kind, "My Server"));
        assert!(info.key_hint.is_some());
        let mut change = draft("Studio", "https://ai.example.com/v1/");
        change.instead_of = Some(kind);
        let (same, _) = providers.save_own(change).unwrap();
        assert_eq!(same, kind);
        let chosen = providers.choose("own-my-server/big", &Choice::default());
        assert_eq!(chosen.unwrap().model.endpoint.key.unwrap().reveal(), "sk-1");
        assert_eq!(providers.name(kind), "Studio");

        providers.remove_own(kind).unwrap();
        assert_eq!(providers.infos().len(), usual);
        assert_eq!(load().infos().len(), usual);
        assert!(keys.read("own-my-server").unwrap().is_none());
    }

    #[test]
    fn what_can_not_work_is_said_before_it_is_saved() {
        let mut providers =
            Providers::load(None, Arc::new(MemoryKeys::default()), PlanSite::default());
        let usual = providers.infos().len();
        let mut why = |draft| providers.save_own(draft).err().unwrap();
        assert_eq!(why(draft(" ", "a.com")), "Give it a name.");
        assert_eq!(why(draft("A", " ")), "Write its address.");
        assert_eq!(
            why(draft("groq", "a.com")),
            "There is already a provider named groq."
        );
        let mut open = draft("A", "http://ai.example.com");
        open.api_key = Some("k".into());
        assert_eq!(why(open), "The address has to start with https://");
        assert_eq!(
            why(draft("A", "a b://c")),
            "The address has to start with https://"
        );
        let mut gone = draft("A", "a.com");
        gone.instead_of = Some(ProviderKind::Own(1));
        assert_eq!(why(gone), "This provider is gone.");
        assert_eq!(providers.infos().len(), usual);
    }

    #[test]
    fn names_that_look_the_same_do_not_mix() {
        let mut providers =
            Providers::load(None, Arc::new(MemoryKeys::default()), PlanSite::default());
        let mut add = |name| providers.save_own(draft(name, "localhost:1")).unwrap().0;
        let kinds = [add("a b"), add("a-b"), add("ăâ"), add("șț")];
        for (i, kind) in kinds.iter().enumerate() {
            assert!(!kinds[..i].contains(kind));
        }
        let slugs = kinds.map(|kind| providers.slug(kind).to_owned());
        assert_eq!(slugs, ["own-a-b", "own-a-b-2", "own-", "own--2"]);
    }

    #[test]
    fn typed_models_are_enough_when_there_is_no_list() {
        let mut providers =
            Providers::load(None, Arc::new(MemoryKeys::default()), PlanSite::default());
        let (kind, check) = providers.save_own(draft("A", "localhost:1")).unwrap();
        let number = check.unwrap().number;
        let no_list = || Err(Failure::Refused("Not found".into()));
        providers.checked(kind, number, no_list());
        assert_eq!(
            status(&providers, kind),
            ProviderStatus::Failed(NO_LIST.into())
        );

        let mut typed = draft("A", "localhost:1");
        typed.instead_of = Some(kind);
        typed.own.models = ["big", " small ", "big", ""].map(Into::into).to_vec();
        typed.own.speaks = Speaks::OpenAi;
        let (_, check) = providers.save_own(typed).unwrap();
        let number = check.unwrap().number;
        providers.checked(kind, number, no_list());
        let connected = ProviderStatus::Connected { models: 2 };
        assert_eq!(status(&providers, kind), connected);
        let mut big = RemoteModel::named("big");
        big.context_window = Some(9000);
        let listed = vec![big, RemoteModel::named("other")];
        providers.checked(kind, number, Ok(listed));
        assert_eq!(status(&providers, kind), connected);
        let chosen = providers.choose("own-a/big", &Choice::default()).unwrap();
        assert_eq!(chosen.model.budget.most, 9000);
        providers.checked(kind, number, Err(Failure::KeyRejected));
        let refused = ProviderStatus::Failed("It asks for an API key".into());
        assert_eq!(status(&providers, kind), refused);
    }
}
