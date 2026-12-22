use common::ProviderStatus;

use super::*;
use crate::storage::MemoryKeys;
use agent::fake::TestFolder;
use agent::provider::Thought;

const GROQ: ProviderKind = ProviderKind::Groq;

fn model(id: &str) -> RemoteModel {
    RemoteModel {
        id: id.into(),
        name: None,
        context_window: Some(131_072),
        longest_answer: None,
        thinking: Thinking::Never,
    }
}

fn with_key(key: &str) -> ProviderUpdate {
    ProviderUpdate {
        kind: GROQ,
        enabled: true,
        api_key: Some(key.into()),
        base_url: String::new(),
    }
}

fn groq(providers: &Providers) -> ProviderInfo {
    providers.infos().remove(0)
}

#[test]
fn a_key_turns_into_models() {
    let mut providers = Providers::load(None, Box::new(MemoryKeys::default()));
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
    let chosen = providers.choose("groq/openai/gpt-oss-120b", true).unwrap();
    assert_eq!(chosen.model.name, "openai/gpt-oss-120b");
    assert_eq!(chosen.model.budget.most, 8000);
    assert!(providers.choose("groq/unknown", true).is_none());
}

#[test]
fn an_old_check_changes_nothing() {
    let mut providers = Providers::load(None, Box::new(MemoryKeys::default()));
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
    let load = || Providers::load(Some(folder.path()), Box::new(keys.clone()));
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
        providers.choose("groq/m", true).unwrap().model.budget.most,
        131_072
    );
    assert!(providers.answered(GROQ) && providers.connected() == 1);
}

#[test]
fn keys_are_never_written_to_a_file() {
    let folder = TestFolder::new("providers-secret");
    let keys = MemoryKeys::default();
    let mut providers = Providers::load(Some(folder.path()), Box::new(keys.clone()));
    providers.update(with_key("gsk_very_secret")).unwrap();
    let written = std::fs::read_to_string(folder.path().join("providers.toml")).unwrap();
    assert!(written.contains("[groq]") && !written.contains("secret"));
    providers.forget_key(GROQ).unwrap();
    assert!(keys.read("groq").unwrap().is_none());
    assert_eq!(groq(&providers).key_hint, None);
}

#[test]
fn a_rejected_key_hides_the_models() {
    let mut providers = Providers::load(None, Box::new(MemoryKeys::default()));
    let check = providers.update(with_key("gsk_12345678")).unwrap().unwrap();
    providers.checked(GROQ, check.number, Ok(vec![model("m")]));
    providers.key_rejected(GROQ);
    assert!(!providers.models()[0].available);
    assert!(providers.choose("groq/m", true).is_none());
    assert!(providers.next_check().is_none());
}

#[test]
fn the_free_provider_stays_the_first_choice() {
    let claude = ProviderKind::Anthropic;
    let mut providers = Providers::load(None, Box::new(MemoryKeys::default()));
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
    let chosen = providers.choose("anthropic/claude-opus-5-6", true).unwrap();
    assert_eq!(chosen.model.longest_answer, Some(128_000));
    assert_eq!(chosen.model.thought, Some(Thought::Usual));
    let quick = providers.choose("anthropic/claude-opus-5-6", false);
    assert_eq!(quick.unwrap().model.thought, Some(Thought::Off));
    assert_eq!(thought(Thinking::Reducible, true), None);
    assert_eq!(thought(Thinking::Reducible, false), Some(Thought::Brief));
    assert_eq!(thought(Thinking::Always, false), None);
    let sonnet = providers.choose("anthropic/claude-sonnet-5-6", false);
    assert_eq!(sonnet.unwrap().model.thought, None);

    let check = providers.update(with_key("gsk_12345678")).unwrap().unwrap();
    let found = vec![model("openai/gpt-oss-120b")];
    providers.checked(GROQ, check.number, Ok(found));
    assert_eq!(providers.default_model(), "groq/openai/gpt-oss-120b");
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
        assert_eq!(providers.named(written).as_deref(), id, "{written}");
    }
    assert!(can_be_another("haiku") && can_be_another("claude-opus-4-8"));
    assert!(!can_be_another("gpt-oss-120b"));
}

#[test]
fn openai_and_gemini_need_only_a_key() {
    let mut providers = Providers::load(None, Box::new(MemoryKeys::default()));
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
        assert_eq!(providers.choose(&chosen, true).unwrap().kind, kind);
    }
    assert_eq!(providers.connected(), 2);
    assert_eq!(providers.default_model(), "google/gemini-helium");
}

#[test]
fn a_model_on_another_computer_is_found_again() {
    let atomic = ProviderKind::AtomicChat;
    let keys = MemoryKeys::default();
    let mut providers = Providers::load(None, Box::new(keys.clone()));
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
    assert!(providers.choose("atomic-chat/qwen3-coder", true).is_some());

    let check = providers.check(atomic).unwrap();
    providers.checked(atomic, check.number, Err(Failure::Unreachable));
    assert!(providers.choose("atomic-chat/qwen3-coder", true).is_none());
    let later = providers.next_check().unwrap();
    let again = providers.due(later).remove(0);
    assert!(providers.choose("atomic-chat/qwen3-coder", true).is_none());
    providers.checked(atomic, again.number, Ok(vec![model("qwen3-coder")]));
    assert!(providers.choose("atomic-chat/qwen3-coder", true).is_some());

    let check = providers.forget_key(atomic).unwrap().unwrap();
    assert!(check.endpoint.key.is_none() && keys.read("atomic-chat").unwrap().is_none());
}
