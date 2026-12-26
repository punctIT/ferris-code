use agent::fake::{EMAIL, FakeModel, FakePlan, Reply, TestFolder};
use common::{
    Activity, AskAbout, AskReply, Block, ClientRequest, Notice, PlanState, ProviderInfo,
    ProviderKind, ProviderStatus, Remedy, ServerEvent, SignInStep, ToolStatus,
};
use serde_json::{Value, json};

use crate::sessions::tests::{App, assistant, user};
use crate::storage::MemoryKeys;

const PLAN: ProviderKind = ProviderKind::ChatGpt;
const ASTRA: &str = "chatgpt/gpt-6.3-astra";

struct Desk {
    folder: TestFolder,
    keys: MemoryKeys,
    model: FakeModel,
    site: FakePlan,
}

impl Desk {
    fn new(name: &str, replies: Vec<Reply>) -> Self {
        let model = FakeModel::start(replies);
        let offered = json!({ "models": [
            { "slug": "gpt-6.3-astra", "display_name": "GPT-6.3 Astra", "visibility": "list" },
        ]});
        model.set_models(Reply::status(200, &offered.to_string()));
        Self {
            folder: TestFolder::new(name),
            keys: MemoryKeys::default(),
            model,
            site: FakePlan::start(),
        }
    }

    fn open(&self) -> App {
        let site = self.site.with(&self.model);
        App::start_with(self.folder.path().into(), &self.keys, site, None)
    }
}

impl App {
    fn sign_in(&self, step: SignInStep) {
        self.ask(ClientRequest::SignInProvider { kind: PLAN, step });
    }

    #[track_caller]
    fn until_plan<T>(&self, mut found: impl FnMut(PlanState, ProviderInfo) -> Option<T>) -> T {
        self.wait_for(|event| {
            let ServerEvent::Providers(infos) = event else {
                return None;
            };
            let info = infos.into_iter().find(|info| info.kind == PLAN)?;
            found(info.plan.clone()?.state, info)
        })
    }

    #[track_caller]
    fn sign_in_page(&self) -> String {
        self.sign_in(SignInStep::Start);
        self.wait_for(|event| match event {
            ServerEvent::SignInPage(page) => Some(page),
            _ => None,
        })
    }

    #[track_caller]
    fn enter(&self, site: &FakePlan) {
        site.let_in(&self.sign_in_page());
        self.until_plan(|state, info| {
            let connected = matches!(info.status, ProviderStatus::Connected { models: 1 });
            (state.is_in() && connected).then_some(())
        });
    }
}

fn says(text: &str) -> Reply {
    let content = json!([{ "type": "output_text", "text": text }]);
    Reply::responses(&[json!({ "type": "message", "role": "assistant", "content": content })])
}

fn calls(name: &str, input: &Value) -> Reply {
    Reply::responses(&[json!({
        "type": "function_call", "id": "fc_1", "call_id": "call_1",
        "name": name, "arguments": input.to_string(),
    })])
}

fn notice(blocks: &[Block]) -> Option<&Notice> {
    blocks.iter().find_map(|block| match block {
        Block::Notice(notice) => Some(notice),
        _ => None,
    })
}

#[test]
fn an_agent_works_on_a_plan_and_stays_signed_in() {
    let write = json!({ "path": "hello.txt", "content": "Hi\n" });
    let replies = vec![calls("write_file", &write), says("Done"), says("Again")];
    let desk = Desk::new("plan-agent", replies);
    let app = desk.open();
    let known = |info: &ProviderInfo| info.kind == PLAN && !info.is_ready();
    assert!(app.welcome.providers.iter().any(known));
    app.enter(&desk.site);

    let folder = desk.folder.path().join("work");
    std::fs::create_dir_all(&folder).unwrap();
    let session = app.new_project(folder.clone());
    app.say_to(session, ASTRA, "Write it");
    let ask = app.wait_for_ask();
    assert!(matches!(ask.about, AskAbout::Permission { .. }));
    app.ask(ClientRequest::Reply {
        session,
        ask: ask.id,
        reply: AskReply::AllowOnce,
    });
    app.wait_until(Activity::Done);
    let written = std::fs::read_to_string(folder.join("hello.txt")).unwrap();
    assert_eq!(written, "Hi\n");
    let (_, blocks) = app.messages(session).pop().unwrap();
    let passed = |block: &Block| matches!(block, Block::Tool(t) if t.status == ToolStatus::Passed);
    assert!(blocks.iter().any(passed));
    let asked = desk.model.requests().remove(0);
    assert_eq!(asked.path, "/v1/responses");
    assert_eq!(asked.header("authorization"), Some("Bearer plan-1"));
    app.quit();

    let app = desk.open();
    app.until_offered(ASTRA, true);
    app.say_to(session, ASTRA, "And now?");
    app.wait_until(Activity::Done);
    let talk = app.messages(session);
    assert_eq!(
        talk[talk.len() - 2..],
        [user("And now?"), assistant("Again")]
    );
    app.quit();
    let saved = std::fs::read_to_string(desk.folder.path().join("providers.toml")).unwrap();
    assert!(!saved.contains("plan-") && !saved.contains(EMAIL));
}

#[test]
fn signing_out_takes_the_models_away_at_once() {
    let desk = Desk::new("plan-out", Vec::new());
    let app = desk.open();
    app.enter(&desk.site);
    app.sign_in(SignInStep::Leave);
    let info = app.until_plan(|state, info| (state == PlanState::Out).then_some(info));
    assert_eq!(info.status, ProviderStatus::NotConfigured);
    app.until_offered(ASTRA, false);
    app.quit();
    let again = desk.open();
    let still = |info: &ProviderInfo| info.kind == PLAN && info.is_ready();
    assert!(!again.welcome.providers.iter().any(still));
    again.quit();
}

#[test]
fn a_visit_can_be_given_up_and_started_again() {
    let desk = Desk::new("plan-give-up", Vec::new());
    let app = desk.open();
    app.sign_in_page();
    app.sign_in(SignInStep::GiveUp);
    let info = app.until_plan(|state, info| (state == PlanState::Out).then_some(info));
    assert_eq!(info.status, ProviderStatus::NotConfigured);
    app.enter(&desk.site);
    app.quit();
}

#[test]
fn a_visit_that_fails_says_why() {
    let desk = Desk::new("plan-refused", Vec::new());
    let app = desk.open();
    desk.site.give_only("openid email");
    desk.site.let_in(&app.sign_in_page());
    let status = app.until_plan(|state, info| {
        let over = state == PlanState::Out && info.status != ProviderStatus::NotConfigured;
        over.then_some(info.status)
    });
    assert!(matches!(status, ProviderStatus::Failed(why) if !why.is_empty()));
    app.quit();
}

#[test]
fn a_used_up_plan_and_an_ended_sign_in_say_what_to_do() {
    let used_up = json!({ "error": { "code": "subscription_sharing_usage_limit_exceeded" } });
    let used_up = Reply::status(429, &used_up.to_string());
    let desk = Desk::new("plan-used-up", vec![used_up]);
    let app = desk.open();
    app.enter(&desk.site);
    let session = app.new_session();
    app.say_to(session, ASTRA, "Hi");
    app.wait_until(Activity::Idle);
    let (_, blocks) = app.messages(session).pop().unwrap();
    let told = notice(&blocks).unwrap();
    assert_eq!(told.remedy, Some(Remedy::SeeUsage(PLAN)));

    for _ in 0..2 {
        desk.model.reply(Reply::status(401, "{}"));
    }
    app.say_to(session, ASTRA, "And now?");
    app.wait_until(Activity::Idle);
    let (_, blocks) = app.messages(session).pop().unwrap();
    let told = notice(&blocks).unwrap();
    assert_eq!(told.remedy, Some(Remedy::CheckProviders));
    app.quit();
}
