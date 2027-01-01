use crate::providers::tests::*;

#[test]
fn a_key_turns_into_models() {
    let mut providers = Providers::load(None, Arc::new(MemoryKeys::default()), PlanSite::default());
    assert_eq!(groq(&providers).status, ProviderStatus::NotConfigured);
    assert_eq!(providers.default_model(), "");

    let check = providers.update(with_key(" gsk_12345678 ")).unwrap();
    let check = check.unwrap();
    assert_eq!(check.endpoint.base_url, "https://api.groq.com/openai/v1");
    assert_eq!(check.endpoint.key.unwrap().reveal(), "gsk_12345678");
    assert_eq!(groq(&providers).status, ProviderStatus::Checking);

    let found = vec![model("a/first"), model("openai/gpt-oss-120b")];
    assert!(providers.checked(GROQ, check.number, Ok(found)));
    let connected = ProviderStatus::Connected { models: 2 };
    assert_eq!(groq(&providers).status, connected);
    assert_eq!(providers.connected(), 1);
    assert_eq!(providers.default_model(), "groq/openai/gpt-oss-120b");
    let chosen = providers
        .choose("groq/openai/gpt-oss-120b", &Choice::default())
        .unwrap();
    assert_eq!(chosen.model.name, "openai/gpt-oss-120b");
    assert_eq!(chosen.model.budget.most, 8000);
    assert!(
        providers
            .choose("groq/unknown", &Choice::default())
            .is_none()
    );
}

#[test]
fn an_old_check_changes_nothing() {
    let mut providers = Providers::load(None, Arc::new(MemoryKeys::default()), PlanSite::default());
    let first = providers.update(with_key("gsk_first")).unwrap().unwrap();
    let second = providers.update(with_key("gsk_second")).unwrap().unwrap();
    assert!(!providers.checked(GROQ, first.number, Err(Failure::KeyRejected)));
    assert!(providers.checked(GROQ, second.number, Ok(vec![model("m")])));
    assert_eq!(providers.connected(), 1);
}

#[test]
fn without_internet_the_known_models_stay() {
    let folder = TestFolder::new("providers-offline");
    let keys = MemoryKeys::default();
    let load = || {
        Providers::load(
            Some(folder.path()),
            Arc::new(keys.clone()),
            PlanSite::default(),
        )
    };
    let mut providers = load();
    let check = providers.update(with_key("gsk_12345678")).unwrap().unwrap();
    providers.checked(GROQ, check.number, Ok(vec![model("m")]));
    providers.learn_limit(GROQ, "m", 250_000);

    let mut providers = load();
    assert_eq!(groq(&providers).key_hint.as_deref(), Some("gsk_12…5678"));
    let check = providers.check(GROQ).unwrap();
    providers.checked(GROQ, check.number, Err(Failure::Unreachable));
    let status = ProviderStatus::Unreachable("Can't reach Groq".into());
    assert_eq!(groq(&providers).status, status);
    assert!(providers.models()[0].available);
    assert!(providers.next_check().is_some());
    assert_eq!(
        providers
            .choose("groq/m", &Choice::default())
            .unwrap()
            .model
            .budget
            .most,
        131_072
    );
    assert!(providers.answered(GROQ) && providers.connected() == 1);
}

#[test]
fn keys_are_never_written_to_a_file() {
    let folder = TestFolder::new("providers-secret");
    let keys = MemoryKeys::default();
    let mut providers = Providers::load(
        Some(folder.path()),
        Arc::new(keys.clone()),
        PlanSite::default(),
    );
    providers.update(with_key("gsk_very_secret")).unwrap();
    let written = std::fs::read_to_string(folder.path().join("providers.toml")).unwrap();
    assert!(written.contains("[groq]") && !written.contains("secret"));
    providers.forget_key(GROQ).unwrap();
    assert!(keys.read("groq").unwrap().is_none());
    assert_eq!(groq(&providers).key_hint, None);
}

#[test]
fn a_rejected_key_hides_the_models() {
    let mut providers = Providers::load(None, Arc::new(MemoryKeys::default()), PlanSite::default());
    let check = providers.update(with_key("gsk_12345678")).unwrap().unwrap();
    providers.checked(GROQ, check.number, Ok(vec![model("m")]));
    providers.rejected(GROQ, &Failure::KeyRejected);
    assert!(!providers.models()[0].available);
    assert!(providers.choose("groq/m", &Choice::default()).is_none());
    assert!(providers.next_check().is_none());
}

#[test]
fn openai_and_gemini_need_only_a_key() {
    let mut providers = Providers::load(None, Arc::new(MemoryKeys::default()), PlanSite::default());
    let known = [
        (ProviderKind::OpenAi, "https://api.openai.com/v1", "gpt-5.5"),
        (
            ProviderKind::Google,
            "https://generativelanguage.googleapis.com/v1beta",
            "gemini-helium",
        ),
    ];
    for (kind, address, id) in known {
        let update = ProviderUpdate {
            kind,
            ..with_key("a_long_enough_key")
        };
        let check = providers.update(update).unwrap().unwrap();
        assert_eq!(check.endpoint.base_url, address);
        providers.checked(kind, check.number, Ok(vec![model(id)]));
        let chosen = format!("{}/{id}", providers.slug(kind));
        assert_eq!(
            providers.choose(&chosen, &Choice::default()).unwrap().kind,
            kind
        );
    }
    assert_eq!(providers.connected(), 2);
    assert_eq!(providers.default_model(), "google/gemini-helium");
}
