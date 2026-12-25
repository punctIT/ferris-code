use common::{AllowedModels, ModelInfo, SubagentKind, SubagentState};
use serde_json::{Value, json};

use crate::sessions::tests::project::changing::Work;
use crate::sessions::tests::subagents::running::{asked_to, cards, done_in, errand, send};
use crate::sessions::tests::*;

const ELSEWHERE: &str = "atomic-chat/qwen-9";

fn on(model: &str, title: &str) -> (&'static str, Value) {
    let (name, mut input) = errand("explore", title);
    input["model"] = json!(model);
    (name, input)
}

fn talks(model: &FakeModel) -> usize {
    let asked = model.requests().into_iter();
    asked.filter(|asked| !asked.body.is_empty()).count()
}

impl Work {
    pub(in crate::sessions::tests) fn connect_elsewhere(&self, model: &FakeModel, enabled: bool) {
        self.app.ask(ClientRequest::UpdateProvider(ProviderUpdate {
            kind: ProviderKind::AtomicChat,
            enabled,
            api_key: None,
            base_url: model.url(),
        }));
        self.app.wait_for(|event| match event {
            ServerEvent::Models { models, .. } => {
                let known = |m: &ModelInfo| m.provider == ProviderKind::AtomicChat && m.available;
                (models.iter().any(known) == enabled).then_some(())
            }
            _ => None,
        });
    }

    fn allow(&self, allowed: AllowedModels) {
        self.app.ask(ClientRequest::AllowAgentModels(allowed));
        self.app.wait_for(|event| match event {
            ServerEvent::AgentModels(now) => (now == allowed).then_some(()),
            _ => None,
        });
    }

    fn exploring_with(&self, model: &str) {
        let mut how = how(PermissionMode::AskBeforeEdits);
        how.agents.explore = Some(model.into());
        self.app.ask(ClientRequest::SendPrompt {
            session: self.session,
            text: "Look".into(),
            pictures: Vec::new(),
            how,
        });
        self.is_now(self.session, Activity::Done);
    }

    fn scout_wants(&self, model: &str) {
        let file = format!("---\ndescription: Looks around\nmodel: {model}\n---\n");
        self.folder.write("app/.agents/agents/scout.md", &file);
    }
}

#[test]
fn an_agent_can_use_the_model_of_another_provider() {
    let work = Work::new(
        "helper-elsewhere",
        vec![
            send(&[errand("explore", "Look here")]),
            Reply::answer(&["It looks"]),
            Reply::answer(&["One"]),
            send(&[errand("explore", "Look again")]),
            Reply::answer(&["It is away"]),
        ],
    );
    let elsewhere = FakeModel::start(vec![Reply::answer(&["It says one"])]);
    elsewhere.offer(&["org/qwen-9.gguf"]);
    let say = || {
        let mut how = how(PermissionMode::AskBeforeEdits);
        how.agents.explore = Some("atomic-chat/org/qwen-9.gguf".into());
        work.app.ask(ClientRequest::SendPrompt {
            session: work.session,
            text: "Look".into(),
            pictures: Vec::new(),
            how,
        });
        work.is_now(work.session, Activity::Done);
    };
    work.allow(AllowedModels::AnyModel);
    work.connect_elsewhere(&elsewhere, true);
    say();
    let cards = cards(&work.app.messages(work.session));
    assert_eq!(cards[0].state, SubagentState::Done);
    assert_eq!(cards[0].model.as_deref(), Some("qwen-9"));
    let asked = elsewhere.requests().into_iter();
    let asked: Vec<_> = asked.filter(|asked| !asked.body.is_empty()).collect();
    assert_eq!(asked.len(), 1);
    assert!(asked[0].body.contains("org/qwen-9.gguf"));
    assert!(!format!("{asked:?}").contains("gsk_"));
    assert_eq!(work.model.requests().len(), 3);
    let spent = work.details().spent;
    let spent = spent.iter().map(|on| (on.provider, on.spent.requests));
    let spent: Vec<_> = spent.collect();
    assert_eq!(
        spent,
        [(ProviderKind::Groq, 3), (ProviderKind::AtomicChat, 1)]
    );

    work.connect_elsewhere(&elsewhere, false);
    say();
    let last = &work.model.requests()[4].body;
    assert!(last.contains("can't be used right now"));
    work.app.quit();
}

#[test]
fn the_user_can_ask_for_an_agent_with_another_model() {
    let work = Work::new(
        "helper-asked-model",
        vec![
            send(&[
                on("Atomic Chat", "Look"),
                on("gemini", "Look"),
                errand("explore", "Look"),
            ]),
            Reply::answer(&["Here"]),
            Reply::answer(&["Ok"]),
        ],
    );
    let elsewhere = FakeModel::start(vec![Reply::answer(&["There"])]);
    elsewhere.offer(&["qwen-9"]);
    work.allow(AllowedModels::AnyModel);
    work.connect_elsewhere(&elsewhere, true);
    work.app.ask(ClientRequest::SendPrompt {
        session: work.session,
        text: "Send one with the local model".into(),
        pictures: Vec::new(),
        how: how(PermissionMode::AskBeforeEdits),
    });
    work.is_now(work.session, Activity::Done);
    let cards = cards(&work.app.messages(work.session));
    let models: Vec<_> = cards.iter().map(|card| card.model.as_deref()).collect();
    assert_eq!(models, [Some("qwen-9"), None]);
    assert!(cards.iter().all(|card| card.state == SubagentState::Done));
    let requests = work.model.requests();
    assert!(
        requests[0]
            .body
            .contains("groq: fake-1; atomic chat: qwen-9")
    );
    let last = &requests.last().unwrap().body;
    assert!(last.contains("No model that can work as an agent fits") && last.contains("There"));
    work.app.quit();
}

#[test]
fn a_file_can_name_the_model_of_its_agent() {
    let work = Work::new(
        "helper-own-model",
        vec![
            send(&[errand("scout", "Look")]),
            Reply::answer(&["It is away"]),
            send(&[errand("scout", "Look again")]),
            Reply::answer(&["It looks"]),
            Reply::answer(&["Ok"]),
        ],
    );
    work.allow(AllowedModels::AnyModel);
    work.model.reply_to(&asked_to("Look again"), done_in(0));
    work.folder.write(
        "app/.agents/agents/scout.md",
        "---\ndescription: Looks around\nmodel: qwen-9\n---\n",
    );
    let say = |chosen: Option<&str>| {
        let mut how = how(PermissionMode::AskBeforeEdits);
        let kind = SubagentKind::Own("scout".into());
        how.agents.set(kind, chosen.map(str::to_owned));
        work.app.ask(ClientRequest::SendPrompt {
            session: work.session,
            text: "Look".into(),
            pictures: Vec::new(),
            how,
        });
        work.is_now(work.session, Activity::Done);
    };
    say(None);
    let requests = work.model.requests();
    assert_eq!(requests.len(), 2);
    assert!(requests[1].body.contains("asks for the model qwen-9"));
    let own = MODEL.to_owned();
    say(Some(&own));
    assert_eq!(work.model.requests().len(), 6);
    let cards = cards(&work.app.messages(work.session));
    assert_eq!(cards.last().unwrap().state, SubagentState::Done);
    work.app.quit();
}

#[test]
fn an_agent_stays_on_the_model_of_the_conversation() {
    let work = Work::new(
        "helper-same-model",
        vec![
            send(&[
                errand("explore", "Look here"),
                errand("scout", "Look there"),
                on("Atomic Chat", "Look away"),
            ]),
            Reply::answer(&["Ok"]),
        ],
    );
    assert_eq!(work.app.welcome.agent_models, AllowedModels::SameModel);
    work.model.reply_to(&asked_to("Look here"), done_in(0));
    work.model.reply_to(&asked_to("Look there"), done_in(0));
    work.scout_wants("qwen-9");
    let elsewhere = FakeModel::start(Vec::new());
    elsewhere.offer(&["qwen-9"]);
    work.connect_elsewhere(&elsewhere, true);
    work.exploring_with(ELSEWHERE);
    let cards = cards(&work.app.messages(work.session));
    let ran: Vec<_> = cards.iter().map(|card| (card.state, &card.model)).collect();
    assert_eq!(ran, [(SubagentState::Done, &None); 2]);
    assert_eq!(talks(&elsewhere), 0);
    let requests = work.model.requests();
    let first = &requests[0].body;
    assert!(first.contains("Settings > Agents can allow it") && !first.contains("qwen-9"));
    let last = &requests.last().unwrap().body;
    assert!(last.contains("only with the model of this conversation"));
    work.app.quit();
}

#[test]
fn an_agent_can_have_another_model_of_the_same_provider() {
    let work = Work::new(
        "helper-same-provider",
        vec![
            send(&[
                errand("explore", "Look here"),
                errand("scout", "Look there"),
                on("Atomic Chat", "Look away"),
            ]),
            Reply::answer(&["Ok"]),
        ],
    );
    work.model.reply_to(&asked_to("Look here"), done_in(0));
    work.model.reply_to(&asked_to("Look there"), done_in(0));
    work.scout_wants("qwen-9");
    let elsewhere = FakeModel::start(Vec::new());
    elsewhere.offer(&["qwen-9"]);
    work.connect_elsewhere(&elsewhere, true);
    work.model.offer(&["fake-1", "fake-2"]);
    work.app
        .ask(ClientRequest::TestProvider(ProviderKind::Groq));
    work.app.wait_for(|event| match event {
        ServerEvent::Models { models, .. } => {
            let known = |model: &ModelInfo| model.id == "groq/fake-2";
            models.iter().any(known).then_some(())
        }
        _ => None,
    });
    work.allow(AllowedModels::SameProvider);
    work.exploring_with("groq/fake-2");
    let cards = cards(&work.app.messages(work.session));
    let ran: Vec<_> = cards.iter().map(|card| card.model.as_deref()).collect();
    assert_eq!(ran, [Some("fake-2"), None]);
    assert_eq!(talks(&elsewhere), 0);
    let requests = work.model.requests();
    let first = &requests[0].body;
    assert!(first.contains("groq: fake-1, fake-2") && !first.contains("qwen-9"));
    let last = &requests.last().unwrap().body;
    assert!(last.contains("only with the provider of this conversation"));
    work.app.quit();
}

#[test]
fn an_agent_that_goes_on_comes_back_to_the_allowed_model() {
    let work = Work::new(
        "helper-comes-back",
        vec![
            send(&[errand("explore", "Look here")]),
            Reply::answer(&["It looks"]),
            Reply::answer(&["Ok"]),
        ],
    );
    work.model
        .reply_to("Look once more", Reply::answer(&["Seen here"]));
    let elsewhere = FakeModel::start(vec![Reply::answer(&["Seen there"])]);
    elsewhere.offer(&["qwen-9"]);
    work.allow(AllowedModels::AnyModel);
    work.connect_elsewhere(&elsewhere, true);
    work.exploring_with(ELSEWHERE);
    let first = cards(&work.app.messages(work.session));
    assert_eq!(first[0].model.as_deref(), Some("qwen-9"));

    work.allow(AllowedModels::SameModel);
    let mut how = how(PermissionMode::AskBeforeEdits);
    how.choice.model = ELSEWHERE.into();
    work.app.ask(ClientRequest::SendPrompt {
        session: first[0].session,
        text: "Look once more".into(),
        pictures: Vec::new(),
        how,
    });
    work.is_now(work.session, Activity::Done);
    assert_eq!(talks(&elsewhere), 1);
    let last = work.model.requests().pop().unwrap().body;
    assert!(last.contains("Look once more") && last.contains("fake-1"));
    let after = cards(&work.app.messages(work.session));
    assert_eq!(
        (after[0].state, &after[0].model),
        (SubagentState::Done, &None)
    );
    work.app.quit();
}
