use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};
use std::thread;

use serde_json::{Value, json};

use super::*;
use crate::fake::FakeSite;
use crate::mcp::tests::{Scene, at};
use crate::mcp::{Allowance, Problem, State};
use crate::sign_in::PassKeeper;

#[derive(Clone, Default)]
struct Drawer(Arc<Mutex<BTreeMap<String, String>>>);

impl PassKeeper for Drawer {
    fn read(&self, server: &str) -> Option<String> {
        self.0.lock().unwrap().get(server).cloned()
    }

    fn keep(&self, server: &str, pass: &str) {
        self.0.lock().unwrap().insert(server.into(), pass.into());
    }

    fn forget(&self, server: &str) {
        self.0.lock().unwrap().remove(server);
    }
}

fn scene(site: &FakeSite, drawer: &Drawer) -> Scene {
    let logins = Logins::new(Arc::new(drawer.clone()));
    Scene::with(logins, None, at(site.server(), &[]), Allowance::Given)
}

fn settles(scene: &Scene) -> State {
    scene.settled(|state| !matches!(state, State::Starting | State::SigningIn))
}

fn let_in(scene: &Scene, site: &FakeSite) -> State {
    let person = site.clone();
    scene.server().sign_in(move |page| {
        let person = person.clone();
        thread::spawn(move || assert!(person.let_in(&page).contains("Done. You can close")));
    });
    settles(scene)
}

fn find(scene: &Scene) -> Result<crate::mcp::Answer, Problem> {
    scene.call("find_note", &json!({ "text": "a" }))
}

#[test]
fn a_person_signs_in_once_and_stays_in() {
    let site = FakeSite::start("legacy");
    let drawer = Drawer::default();
    let first = scene(&site, &drawer);
    assert!(matches!(first.started(), State::NeedsSignIn));
    assert!(!first.server().is_signed_in());
    assert!(matches!(let_in(&first, &site), State::Ready(_)));
    assert!(find(&first).is_ok() && first.server().is_signed_in());

    let about: Value = serde_json::from_str(&site.asked("/site/register")[0].body).unwrap();
    let back = about["redirect_uris"][0].as_str().unwrap();
    assert!(back.starts_with("http://127.0.0.1:") && back.ends_with("/callback"));
    let traded = &site.asked("/site/token")[0].body;
    let resource = "resource=http%3A%2F%2F127.0.0.1%3A";
    assert!(traded.contains(resource) && traded.contains("code_verifier="));

    let later = scene(&site, &drawer);
    assert!(matches!(later.started(), State::Ready(_)));
    assert!(find(&later).is_ok());
    assert_eq!(site.asked("/site/register").len(), 1);
}

#[test]
fn an_old_pass_is_changed_for_a_new_one() {
    let site = FakeSite::start("modern");
    let drawer = Drawer::default();
    let scene = scene(&site, &drawer);
    scene.started();
    assert!(matches!(let_in(&scene, &site), State::Ready(_)));
    site.end_the_pass();
    assert!(find(&scene).is_ok());
    assert_eq!(site.asked("/site/token").len(), 2);
    assert!(
        drawer
            .0
            .lock()
            .unwrap()
            .values()
            .all(|pass| pass.contains("again-2"))
    );

    site.give_short_passes();
    site.end_the_pass();
    assert!(find(&scene).is_ok() && find(&scene).is_ok());
    assert_eq!(site.asked("/site/token").len(), 4);

    site.forget_everyone();
    assert_eq!(find(&scene), Err(Problem::SignInNeeded));
    assert!(matches!(settles(&scene), State::NeedsSignIn));
    assert!(drawer.0.lock().unwrap().is_empty());
    assert!(matches!(let_in(&scene, &site), State::Ready(_)));
}

#[test]
fn a_tool_can_ask_for_more_rights() {
    let site = FakeSite::start("legacy");
    let scene = scene(&site, &Drawer::default());
    scene.started();
    let_in(&scene, &site);
    site.want_more("write");
    assert_eq!(find(&scene), Err(Problem::SignInNeeded));
    let pages = Arc::new(Mutex::new(Vec::new()));
    let (person, seen) = (site.clone(), pages.clone());
    scene.server().sign_in(move |page| {
        seen.lock().unwrap().push(page.clone());
        let person = person.clone();
        thread::spawn(move || person.let_in(&page));
    });
    assert!(matches!(settles(&scene), State::Ready(_)));
    let page = pages.lock().unwrap().pop().unwrap();
    assert!(page.contains("/site/sign-in?lang=en&response_type=code"));
    assert!(page.contains("scope=read+write"), "{page}");
    assert!(find(&scene).is_ok());
}

#[test]
fn a_person_can_change_their_mind() {
    let site = FakeSite::start("legacy");
    let scene = scene(&site, &Drawer::default());
    scene.started();
    let person = site.clone();
    scene.server().sign_in(move |page| {
        let person = person.clone();
        thread::spawn(move || person.turn_away(&page));
    });
    let State::Failed { why, .. } = settles(&scene) else {
        panic!("it wasn't let in");
    };
    assert_eq!(why, "The site didn't let you in.");

    assert!(matches!(scene.started(), State::NeedsSignIn));
    scene.server().sign_in(|_| {});
    assert!(matches!(scene.server().state(), State::SigningIn));
    scene.server().give_up_signing_in();
    assert!(matches!(scene.server().state(), State::NeedsSignIn));
    assert!(matches!(let_in(&scene, &site), State::Ready(_)));

    scene.server().sign_out();
    assert!(matches!(
        scene.settled(|state| matches!(state, State::NeedsSignIn)),
        State::NeedsSignIn
    ));
    assert_eq!(site.asked("/site/revoke").len(), 1);
    assert!(!scene.server().is_signed_in());
}

#[test]
fn a_key_of_your_own_is_never_replaced() {
    let site = FakeSite::start("legacy");
    let place = at(site.server(), &[("Authorization", "Bearer mine")]);
    let scene = Scene::with(Logins::default(), None, place, Allowance::Given);
    let State::Failed { why, .. } = scene.started() else {
        panic!("the key is wrong");
    };
    assert_eq!(why, "It doesn't accept the key.");
    assert!(site.asked("/about").is_empty());
}

#[test]
fn nobody_signs_in_where_others_can_listen() {
    let runtime = tokio::runtime::Runtime::new().unwrap();
    let told = Challenge {
        metadata: Some("https://a.invalid/about".into()),
        ..Challenge::default()
    };
    for server in ["http://192.168.1.20/mcp", "http://a.invalid/mcp"] {
        let server = Url::parse(server).unwrap();
        let found = runtime.block_on(Places::find(&Client::new(), &server, &told));
        assert!(found.unwrap_err().contains("isn't safe enough"));
    }
}
