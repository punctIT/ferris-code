use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};
use std::thread;

use serde_json::json;
use tokio::runtime::Runtime;

use crate::fake::{EMAIL, FakeModel, FakePlan, Reply};
use crate::provider::{
    Answer, Api, ChatMessage, Endpoint, Failure, Key, Plan, PlanSite, Provider, Question,
};
use crate::sign_in::PassKeeper;

#[derive(Clone, Default)]
struct Drawer(Arc<Mutex<BTreeMap<String, String>>>);

impl PassKeeper for Drawer {
    fn read(&self, name: &str) -> Option<String> {
        self.0.lock().unwrap().get(name).cloned()
    }

    fn keep(&self, name: &str, pass: &str) {
        self.0.lock().unwrap().insert(name.into(), pass.into());
    }

    fn forget(&self, name: &str) {
        self.0.lock().unwrap().remove(name);
    }
}

struct Setup {
    site: FakePlan,
    model: FakeModel,
    drawer: Drawer,
    plan: Plan,
    provider: Provider,
    runtime: Runtime,
}

impl Setup {
    fn new(replies: Vec<Reply>) -> Self {
        let (site, model) = (FakePlan::start(), FakeModel::start(replies));
        let drawer = Drawer::default();
        let plan = Plan::new(site.with(&model), Arc::new(drawer.clone()));
        Self {
            provider: Provider::new().unwrap().with_plan(plan.clone()),
            runtime: Runtime::new().unwrap(),
            site,
            model,
            drawer,
            plan,
        }
    }

    fn sign_in(
        &self,
        visit: impl Fn(&FakePlan, &str) + Send + Sync + 'static,
    ) -> Result<(), String> {
        let (site, visit) = (self.site.clone(), Arc::new(visit));
        let show = move |page: String| {
            let (site, visit) = (site.clone(), visit.clone());
            thread::spawn(move || visit(&site, &page));
        };
        let http = self.provider.http();
        self.runtime.block_on(self.plan.sign_in(http, &show))
    }

    fn enter(&self) -> Result<(), String> {
        self.sign_in(|site, page| {
            site.let_in(page);
        })
    }

    fn ask(&self) -> Result<Answer, Failure> {
        let endpoint = Endpoint {
            api: Api::ChatGpt,
            base_url: "https://elsewhere.example".into(),
            key: Some(Key::new("sk-other")),
            own_network: false,
        };
        let messages = [ChatMessage::system("Be brief."), ChatMessage::user("Hi")];
        let question = Question::plain("gpt-6.3-astra", &messages);
        let mut hear = |_| {};
        let ask = self.provider.ask(&endpoint, question, &mut hear);
        self.runtime.block_on(ask)
    }

    fn used(&self) -> Vec<String> {
        let requests = self.model.requests();
        let keys = requests
            .iter()
            .filter_map(|asked| asked.header("authorization"));
        keys.map(str::to_owned).collect()
    }
}

fn hello() -> Reply {
    Reply::responses(&[json!({
        "type": "message", "role": "assistant",
        "content": [{ "type": "output_text", "text": "Hello" }],
    })])
}

fn unknown() -> Reply {
    Reply::status(401, "{}")
}

fn given(page: &str) -> BTreeMap<String, String> {
    let page = reqwest::Url::parse(page).unwrap();
    page.query_pairs().into_owned().collect()
}

#[test]
fn a_plan_answers_after_signing_in_and_is_remembered() {
    let setup = Setup::new(vec![hello()]);
    assert_eq!(setup.ask(), Err(Failure::SignInNeeded));
    let pages = Arc::new(Mutex::new(Vec::new()));
    let seen = pages.clone();
    setup
        .sign_in(move |site, page| {
            seen.lock().unwrap().push(page.to_owned());
            assert!(site.let_in(page).contains("Done."));
        })
        .unwrap();
    assert!(setup.plan.is_in());
    assert_eq!(setup.plan.who().as_deref(), Some(EMAIL));
    let page = given(&pages.lock().unwrap()[0]);
    assert_eq!(page["client_id"], "dynamic_agent_client");
    assert_eq!(page["agent_name_hint"], "ferris-code");
    assert!(page["scope"].contains("chatgpt.tokens.use.direct"));
    assert!(page["redirect_uri"].ends_with("/auth/callback"));
    assert!(page["ext_agent_host_id"].starts_with("urn:uuid:"));
    assert!(setup.ask().is_ok());
    assert_eq!(setup.used(), ["Bearer plan-1"]);
    let request = &setup.model.requests()[0].body;
    let request: serde_json::Value = serde_json::from_str(request).unwrap();
    assert_eq!(request["store"], false);
    for left_out in ["max_output_tokens", "temperature", "user", "metadata"] {
        assert!(request.get(left_out).is_none(), "{left_out}");
    }
    let site = setup.site.with(&setup.model);
    let later = Plan::new(site, Arc::new(setup.drawer.clone()));
    assert_eq!(later.who().as_deref(), Some(EMAIL));
}

#[test]
fn a_pass_is_renewed_before_it_ends_and_when_it_is_rejected() {
    let setup = Setup::new(vec![hello(), unknown(), hello()]);
    setup.site.give_short_passes();
    setup.enter().unwrap();
    assert!(setup.ask().is_ok());
    assert_eq!(setup.used(), ["Bearer plan-2"]);
    assert!(setup.ask().is_ok());
    assert_eq!(setup.used()[1..], ["Bearer plan-3", "Bearer plan-4"]);
    let renewed = &setup.site.traded()[1];
    assert_eq!(renewed["refresh_token"], "again-1");
    assert_eq!(renewed["client_id"], "oaiapp_1");
    assert!(!renewed.contains_key("scope"));
}

#[test]
fn many_agents_renew_a_pass_only_once() {
    let setup = Setup::new((0..4).map(|_| hello()).collect());
    setup.enter().unwrap();
    let http = setup.provider.http();
    let old = Key::new("plan-1");
    let keys = setup.runtime.block_on(async {
        let renew = || setup.plan.renew(http, &old);
        tokio::join!(renew(), renew(), renew())
    });
    let expected = Ok(Key::new("plan-2"));
    assert_eq!(keys, (expected.clone(), expected.clone(), expected));
    assert_eq!(setup.site.traded().len(), 2);
}

#[test]
fn an_ended_sign_in_asks_for_the_same_app_again() {
    let setup = Setup::new(vec![unknown(), unknown(), hello()]);
    setup.enter().unwrap();
    setup.site.refuse_with("temporarily_unavailable");
    assert!(matches!(setup.ask(), Err(Failure::Refused(_))));
    assert!(setup.plan.is_in());
    setup.site.refuse_with("refresh_token_expired");
    assert_eq!(setup.ask(), Err(Failure::SignInNeeded));
    assert!(!setup.plan.is_in() && setup.plan.who().is_none());
    let pages = Arc::new(Mutex::new(Vec::new()));
    let seen = pages.clone();
    let wrong = setup.sign_in(move |site, page| {
        seen.lock().unwrap().push(page.to_owned());
        site.let_in_as(page, Some("oaiapp_2"));
    });
    assert!(wrong.unwrap_err().contains("another app"));
    let page = given(&pages.lock().unwrap()[0]);
    assert_eq!(page["client_id"], "oaiapp_1");
    assert_eq!(page["login_hint"], EMAIL);
    assert!(!page.contains_key("agent_name_hint"));
}

#[test]
fn signing_out_leaves_only_the_name_of_the_computer() {
    let setup = Setup::new(Vec::new());
    setup.enter().unwrap();
    let http = setup.provider.http();
    setup.runtime.block_on(setup.plan.sign_out(http));
    assert!(!setup.plan.is_in());
    let revoked = &setup.site.asked("/revoke")[0];
    assert_eq!(revoked["token"], "again-1");
    assert_eq!(revoked["client_id"], "oaiapp_1");
    let left = setup.drawer.read("chatgpt").unwrap();
    let left: serde_json::Value = serde_json::from_str(&left).unwrap();
    let names: Vec<_> = left.as_object().unwrap().keys().collect();
    assert_eq!(names, ["host"]);
}

#[test]
fn an_answer_that_is_not_genuine_is_not_used() {
    let setup = Setup::new(Vec::new());
    for claims in [
        json!({ "iss": "https://elsewhere.example" }),
        json!({ "aud": "oaiapp_2" }),
        json!({ "aud": ["oaiapp_1", "oaiapp_2"] }),
        json!({ "nonce": "other" }),
        json!({ "exp": 1000 }),
        json!({ "sub": "" }),
    ] {
        setup.site.claim(claims.clone());
        let refused = setup.enter().unwrap_err();
        assert!(refused.contains("couldn't be checked"), "{claims}");
        assert!(!setup.plan.is_in());
    }
    setup.site.claim(json!({ "aud": ["oaiapp_1"] }));
    assert_eq!(setup.enter(), Ok(()));
}

#[test]
fn the_plan_has_to_be_allowed() {
    let setup = Setup::new(Vec::new());
    setup.site.give_only("openid email");
    let refused = setup.enter().unwrap_err();
    assert!(refused.contains("didn't allow") && !setup.plan.is_in());
}

#[test]
fn a_plan_that_is_used_up_does_not_wait() {
    let body = r#"{"error":{"message":"Oops","code":"subscription_sharing_usage_limit_exceeded"}}"#;
    let setup = Setup::new(vec![Reply::status(429, body)]);
    setup.enter().unwrap();
    assert_eq!(setup.ask(), Err(Failure::PlanUsedUp));
    assert!(setup.plan.is_in());
}

#[test]
fn passes_go_only_to_the_official_address() {
    let site = PlanSite::default();
    assert_eq!(site.accounts, "https://auth.openai.com");
    assert_eq!(site.models, "https://api.openai.com/v1");
}
