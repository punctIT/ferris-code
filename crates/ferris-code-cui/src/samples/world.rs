use common::{
    Activity, AllowedModels, CommandLock, Effort, ModelInfo, PlanInfo, PlanState, ProviderInfo,
    ProviderKind, ProviderStatus, ReleaseInfo, SearchEngine, SearchInfo, SessionId, SessionKind,
    SessionSummary, Sight, Thinking, Welcome, Workspace,
};

use crate::samples::chat::A_CHAT;
use crate::samples::conversation::MAIN;

pub const A_FOLDER: &str = "/home/me/projects/little-shop";

pub fn welcome() -> Welcome {
    Welcome {
        version: "0.1.2".into(),
        about: String::new(),
        sessions: sessions(),
        models: vec![
            model("big", ProviderKind::Groq, "Big Thinker 120B"),
            model("small", ProviderKind::Groq, "Small Thinker 20B"),
            model("other", ProviderKind::Google, "Fast Writer"),
        ],
        default_model: "big".into(),
        providers: providers(),
        search: SearchInfo {
            on: true,
            engine: SearchEngine::default(),
            engines: Vec::new(),
        },
        lock: CommandLock {
            possible: true,
            on: true,
        },
        agent_models: AllowedModels::default(),
        releases: ReleaseInfo::default(),
    }
}

pub fn summary(id: u64, title: &str, folder: Option<&str>) -> SessionSummary {
    SessionSummary {
        id: SessionId(id),
        kind: match folder {
            Some(_) => SessionKind::Code,
            None => SessionKind::Chat,
        },
        title: title.into(),
        pinned: false,
        activity: Activity::Idle,
        workspace: folder.map(|folder| Workspace {
            folder: folder.into(),
            branch: Some("main".into()),
        }),
        parent: None,
        aside: false,
        choice: None,
    }
}

fn sessions() -> Vec<SessionSummary> {
    let mut busy = summary(12, "Make the pictures load faster", Some(A_FOLDER));
    busy.activity = Activity::Working;
    let mut pinned = summary(13, "Ideas for the summer", None);
    pinned.pinned = true;
    vec![
        summary(MAIN, "Fix the total of the basket", Some(A_FOLDER)),
        busy,
        pinned,
        summary(
            14,
            "A page for the garden",
            Some("/home/me/projects/garden"),
        ),
        summary(A_CHAT, "How do tides work?", None),
    ]
}

fn model(id: &str, provider: ProviderKind, name: &str) -> ModelInfo {
    ModelInfo {
        id: id.into(),
        provider,
        name: name.into(),
        short: name.into(),
        available: true,
        uses_tools: true,
        draws: false,
        note: None,
        thinking: Thinking::Optional,
        efforts: vec![Effort::Low, Effort::Medium, Effort::High],
        sight: Sight::No,
    }
}

fn providers() -> Vec<ProviderInfo> {
    let provider = |kind, name: &str, status, key: Option<&str>| ProviderInfo {
        kind,
        name: name.into(),
        label: name.into(),
        needs_key: true,
        takes_key: true,
        key_placeholder: "key_…".into(),
        key_page: Some("https://example.com/keys".into()),
        usage_page: None,
        default_url: "https://example.com/v1".into(),
        enabled: true,
        key_hint: key.map(str::to_owned),
        base_url: "https://example.com/v1".into(),
        own: None,
        plan: None,
        status,
    };
    let connected = ProviderStatus::Connected { models: 2 };
    let failed = ProviderStatus::Failed("The key was refused".into());
    let missing = ProviderStatus::NotConfigured;
    let mut plan = provider(ProviderKind::ChatGpt, "ChatGPT", missing.clone(), None);
    (plan.needs_key, plan.takes_key, plan.key_page) = (false, false, None);
    plan.plan = Some(PlanInfo {
        about: "Plus or Pro".into(),
        state: PlanState::Out,
    });
    vec![
        provider(ProviderKind::Groq, "Groq", connected, Some("gsk_…f3a1")),
        provider(ProviderKind::Google, "Google", failed, Some("AIz…9xQ2")),
        plan,
        provider(ProviderKind::Mistral, "Mistral", missing, None),
    ]
}
