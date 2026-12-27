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
    let mut providers = Providers::load(None, Arc::new(MemoryKeys::default()), PlanSite::default());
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
    let mut providers = Providers::load(None, Arc::new(MemoryKeys::default()), PlanSite::default());
    let mut add = |name| providers.save_own(draft(name, "localhost:1")).unwrap().0;
    let kinds = [add("a b"), add("a-b"), add("ăâ"), add("șț")];
    for (i, kind) in kinds.iter().enumerate() {
        assert!(!kinds[..i].contains(kind));
    }
    let slugs = kinds.map(|kind| providers.slug(kind).to_owned());
    assert_eq!(slugs, ["own-a-b", "own-a-b-2", "own-", "own--2"]);
}

#[test]
fn a_service_on_the_internet_is_not_taken_for_a_small_one_at_home() {
    let mut providers = Providers::load(None, Arc::new(MemoryKeys::default()), PlanSite::default());
    for (address, room) in [("localhost:1", 16_000), ("ai.example.com", 32_000)] {
        let (kind, check) = providers.save_own(draft("A", address)).unwrap();
        let number = check.unwrap().number;
        providers.checked(kind, number, Ok(vec![RemoteModel::named("big")]));
        let chosen = providers.choose("own-a/big", &Choice::default()).unwrap();
        assert_eq!(chosen.model.budget.most, room, "{address}");
        providers.remove_own(kind).unwrap();
    }
}

#[test]
fn typed_models_are_enough_when_there_is_no_list() {
    let mut providers = Providers::load(None, Arc::new(MemoryKeys::default()), PlanSite::default());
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
    let small = || providers.choose("own-a/small", &Choice::default()).unwrap();
    assert_eq!(small().model.budget.most, 16_000);
    let mut told = draft("A", "localhost:1");
    told.instead_of = Some(kind);
    told.own.models = vec!["big".into(), "small".into()];
    told.own.window = Some(128_000);
    let (_, check) = providers.save_own(told).unwrap();
    let number = check.unwrap().number;
    providers.checked(kind, number, no_list());
    let small = providers.choose("own-a/small", &Choice::default());
    assert_eq!(small.unwrap().model.budget.most, 128_000);
    providers.learn_window(kind, "small", 8000);
    let small = providers.choose("own-a/small", &Choice::default());
    assert_eq!(small.unwrap().model.budget.most, 8000);
    let mut told = draft("A", "localhost:1");
    told.instead_of = Some(kind);
    told.own.models = vec!["big".into(), "small".into()];
    told.own.window = Some(32_000);
    let (_, check) = providers.save_own(told).unwrap();
    let number = check.unwrap().number;
    providers.checked(kind, number, no_list());
    let small = providers.choose("own-a/small", &Choice::default());
    assert_eq!(small.unwrap().model.budget.most, 32_000);
    providers.checked(kind, number, Err(Failure::KeyRejected));
    let refused = ProviderStatus::Failed("It asks for an API key".into());
    assert_eq!(status(&providers, kind), refused);
}
