use crate::providers::tests::*;

#[test]
fn the_free_provider_stays_the_first_choice() {
    let claude = ProviderKind::Anthropic;
    let mut providers = Providers::load(None, Arc::new(MemoryKeys::default()), PlanSite::default());
    let update = ProviderUpdate {
        kind: claude,
        ..with_key("sk-ant-api03-abcd1234")
    };
    let check = providers.update(update).unwrap().unwrap();
    assert_eq!(check.endpoint.base_url, "https://api.anthropic.com");
    let opus = RemoteModel {
        name: Some("Claude Opus 5.6".into()),
        longest_answer: Some(128_000),
        thinking: Thinking::Optional,
        sight: Sight::Unknown,
        ..model("claude-opus-5-6")
    };
    let sonnet = model("claude-sonnet-5-6");
    providers.checked(claude, check.number, Ok(vec![sonnet, opus]));
    assert_eq!(providers.default_model(), "anthropic/claude-opus-5-6");
    let shown = &providers.models()[1];
    assert_eq!(
        (shown.name.as_str(), shown.short.as_str()),
        ("Claude Opus 5.6", "Opus 5.6")
    );
    let usual = Choice::default();
    let quick = Choice {
        thinking: false,
        ..Choice::default()
    };
    let chosen = providers
        .choose("anthropic/claude-opus-5-6", &usual)
        .unwrap();
    assert_eq!(chosen.model.longest_answer, Some(128_000));
    assert_eq!(chosen.model.thought, Some(Thought::Usual));
    let chosen = providers.choose("anthropic/claude-opus-5-6", &quick);
    assert_eq!(chosen.unwrap().model.thought, Some(Thought::Off));
    let sonnet = providers.choose("anthropic/claude-sonnet-5-6", &quick);
    assert_eq!(sonnet.unwrap().model.thought, None);

    let check = providers.update(with_key("gsk_12345678")).unwrap().unwrap();
    let found = vec![model("openai/gpt-oss-120b")];
    providers.checked(GROQ, check.number, Ok(found));
    assert_eq!(providers.default_model(), "groq/openai/gpt-oss-120b");
    let open = within(AllowedModels::AnyModel);
    for (written, id) in [
        ("opus", Some("anthropic/claude-opus-5-6")),
        ("Sonnet[1m]", Some("anthropic/claude-sonnet-5-6")),
        ("claude-sonnet-5-6", Some("anthropic/claude-sonnet-5-6")),
        ("Opus 5.6", Some("anthropic/claude-opus-5-6")),
        ("gpt-oss-120b", Some("groq/openai/gpt-oss-120b")),
        ("groq/openai/gpt-oss-120b", Some("groq/openai/gpt-oss-120b")),
        ("haiku", None),
        ("oss", None),
        ("", None),
    ] {
        assert_eq!(providers.named(written, &open).as_deref(), id, "{written}");
    }
    assert!(can_be_another("haiku") && can_be_another("claude-opus-4-8"));
    assert!(!can_be_another("gpt-oss-120b"));
}

#[test]
fn a_model_on_another_computer_is_found_again() {
    let atomic = ProviderKind::AtomicChat;
    let keys = MemoryKeys::default();
    let mut providers = Providers::load(None, Arc::new(keys.clone()), PlanSite::default());
    let update = |key: Option<&str>| ProviderUpdate {
        kind: atomic,
        enabled: true,
        api_key: key.map(Into::into),
        base_url: "192.168.1.20".into(),
    };
    let status = |providers: &Providers| {
        let infos = providers.infos();
        infos.into_iter().find(|p| p.kind == atomic).unwrap().status
    };
    let check = providers.update(update(None)).unwrap().unwrap();
    assert_eq!(check.endpoint.base_url, "http://192.168.1.20:1337/v1");
    assert!(check.endpoint.own_network && check.endpoint.key.is_none());
    providers.checked(atomic, check.number, Err(Failure::KeyRejected));
    let asks = ProviderStatus::Failed("It asks for an API key".into());
    assert_eq!(status(&providers), asks);

    let check = providers.update(update(Some("secret"))).unwrap().unwrap();
    assert_eq!(check.endpoint.key.unwrap().reveal(), "secret");
    providers.checked(atomic, check.number, Ok(vec![model("qwen3-coder")]));
    assert!(
        providers
            .choose("atomic-chat/qwen3-coder", &Choice::default())
            .is_some()
    );

    let check = providers.check(atomic).unwrap();
    providers.checked(atomic, check.number, Err(Failure::Unreachable));
    assert!(
        providers
            .choose("atomic-chat/qwen3-coder", &Choice::default())
            .is_none()
    );
    let later = providers.next_check().unwrap();
    let again = providers.due(later).remove(0);
    assert!(
        providers
            .choose("atomic-chat/qwen3-coder", &Choice::default())
            .is_none()
    );
    providers.checked(atomic, again.number, Ok(vec![model("qwen3-coder")]));
    assert!(
        providers
            .choose("atomic-chat/qwen3-coder", &Choice::default())
            .is_some()
    );

    let check = providers.forget_key(atomic).unwrap().unwrap();
    assert!(check.endpoint.key.is_none() && keys.read("atomic-chat").unwrap().is_none());
}

#[test]
fn models_with_the_same_name_say_who_made_them() {
    let mut providers = Providers::load(None, Arc::new(MemoryKeys::default()), PlanSite::default());
    let check = providers.update(with_key("gsk_12345678")).unwrap().unwrap();
    let found = ["ada/coder-4", "bob/coder-4", "bob/small-4"].map(model);
    providers.checked(GROQ, check.number, Ok(found.into()));
    let models = providers.models();
    let names: Vec<&str> = models.iter().map(|model| model.name.as_str()).collect();
    assert_eq!(names, ["ada/coder-4", "bob/coder-4", "small-4"]);
}

#[test]
fn a_model_for_an_agent_is_found_by_what_the_user_calls_it() {
    let mut providers = Providers::load(None, Arc::new(MemoryKeys::default()), PlanSite::default());
    let open = within(AllowedModels::AnyModel);
    assert_eq!(providers.for_agents(1000, &open), None);
    let connected = [
        (
            GROQ,
            vec![
                "allam-2-7b",
                "openai/gpt-oss-20b",
                "openai/gpt-oss-120b",
                "qwen/qwen3.8-27b",
            ],
        ),
        (
            ProviderKind::Anthropic,
            vec![
                "claude-sonnet-5-6",
                "claude-opus-5-6",
                "claude-opus-4-8",
                "claude-sonnet-5",
            ],
        ),
    ];
    for (kind, ids) in connected {
        let update = ProviderUpdate {
            kind,
            ..with_key("a_long_enough_key")
        };
        let check = providers.update(update).unwrap().unwrap();
        let models = ids.into_iter().map(model).collect();
        providers.checked(kind, check.number, Ok(models));
    }
    for (written, id) in [
        ("Groq", "groq/openai/gpt-oss-120b"),
        ("groq/gpt-oss-20b", "groq/openai/gpt-oss-20b"),
        ("qwen", "groq/qwen/qwen3.8-27b"),
        ("Claude", "anthropic/claude-opus-5-6"),
        ("opus", "anthropic/claude-opus-5-6"),
        ("Claude Opus 4.8", "anthropic/claude-opus-4-8"),
        ("claude-sonnet-5", "anthropic/claude-sonnet-5"),
        ("sonnet 5", "anthropic/claude-sonnet-5"),
        ("Qwen 3.8", "groq/qwen/qwen3.8-27b"),
        ("oss 20b", "groq/openai/gpt-oss-20b"),
    ] {
        let one = Asked::One(id.into());
        assert_eq!(providers.asked_for(written, &open), one, "{written}");
    }
    let sonnets = ["claude-sonnet-5-6", "claude-sonnet-5"];
    let sonnets = sonnets.map(|id| format!("anthropic/{id}"));
    assert_eq!(
        providers.asked_for("sonnet", &open),
        Asked::Several(sonnets.into())
    );
    for written in ["openai", "gemini", "allam-2-7b", " / ", ""] {
        assert_eq!(
            providers.asked_for(written, &open),
            Asked::Nothing,
            "{written}"
        );
    }
    assert_eq!(
        providers.for_agents(1000, &open).unwrap(),
        "groq: gpt-oss-120b, gpt-oss-20b, qwen3.8-27b; claude: claude-opus-5-6, claude-sonnet-5-6, claude-opus-4-8, claude-sonnet-5"
    );
    assert_eq!(
        providers.for_agents(32, &open).unwrap(),
        "groq: gpt-oss-120b and 2 more; claude: claude-opus-5-6 and 3 more"
    );

    let near = within(AllowedModels::SameProvider);
    let known = providers.for_agents(1000, &near);
    assert_eq!(
        known.as_deref(),
        Some("groq: gpt-oss-120b, gpt-oss-20b, qwen3.8-27b")
    );
    let qwen = Asked::One("groq/qwen/qwen3.8-27b".into());
    assert_eq!(providers.asked_for("qwen", &near), qwen);
    let own = Asked::One("groq/openai/gpt-oss-120b".into());
    let same = within(AllowedModels::SameModel);
    assert_eq!(providers.for_agents(1000, &same), None);
    for bounds in [&near, &same] {
        assert_eq!(providers.asked_for("groq", bounds), own);
        assert_eq!(providers.asked_for("claude", bounds), Asked::Nothing);
        assert_eq!(providers.named("claude-opus-5-6", bounds), None);
        assert!(!providers.is_within("anthropic/claude-opus-5-6", bounds));
        assert!(!providers.is_within("gone/some-model", bounds));
        assert!(providers.is_within("groq/openai/gpt-oss-120b", bounds));
    }
    assert_eq!(providers.asked_for("qwen", &same), Asked::Nothing);
    assert!(providers.is_within("groq/qwen/qwen3.8-27b", &near));
    assert!(!providers.is_within("groq/qwen/qwen3.8-27b", &same));
}

#[test]
fn the_effort_fits_the_model() {
    let mut providers = Providers::load(None, Arc::new(MemoryKeys::default()), PlanSite::default());
    let check = providers.update(with_key("gsk_12345678")).unwrap().unwrap();
    let levels = RemoteModel {
        thinking: Thinking::Always,
        efforts: Effort::between(Effort::Low, Effort::High),
        ..model("levels")
    };
    let switch = RemoteModel {
        thinking: Thinking::Optional,
        ..model("switch")
    };
    let known = vec![levels, switch, model("plain")];
    providers.checked(GROQ, check.number, Ok(known));
    let thought = |id: &str, thinking: bool, effort: Option<Effort>| {
        let choice = Choice {
            thinking,
            effort,
            ..Choice::default()
        };
        providers.choose(id, &choice).unwrap().model.thought
    };
    let most = Some(Effort::Max);
    let at = |effort| Some(Thought::At(effort));
    assert_eq!(thought("groq/levels", true, most), at(Effort::High));
    assert_eq!(thought("groq/levels", false, most), at(Effort::Low));
    assert_eq!(thought("groq/levels", true, None), None);
    assert_eq!(thought("groq/switch", true, most), Some(Thought::Usual));
    assert_eq!(thought("groq/switch", false, most), Some(Thought::Off));
    assert_eq!(thought("groq/plain", true, most), None);
    let shown = providers.models();
    assert_eq!(shown.iter().filter(|m| !m.efforts.is_empty()).count(), 1);
}
