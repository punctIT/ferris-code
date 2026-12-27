use PermissionMode::{AskBeforeEdits, AutoAcceptEdits, FullAuto, Plan};

use super::*;

fn place(path: &str, inside: bool) -> Place {
    Place {
        path: path.into(),
        inside,
    }
}

fn in_mode(mode: PermissionMode) -> Permissions {
    let permissions = Permissions::default();
    permissions.set_mode(mode);
    permissions.always_allow("cargo test", false);
    permissions
}

#[test]
fn every_mode_decides_for_every_tool() {
    let ask = Verdict::Ask;
    let plan = Verdict::Never(ONLY_PLANS);
    let git = Verdict::Never(KEPT_BY_GIT);
    let (outside, secrets) = (Concern::OutsideFolder, Concern::MayHoldSecrets);
    let table = [
        (
            AskBeforeEdits,
            [ask(Concern::ChangesFiles), ask(outside), ask(secrets)],
            [ask(Concern::RunsCommand), Verdict::Fine],
        ),
        (
            AutoAcceptEdits,
            [Verdict::Fine, ask(outside), ask(secrets)],
            [ask(Concern::RunsCommand), Verdict::Fine],
        ),
        (Plan, [plan; 3], [plan; 2]),
        (FullAuto, [Verdict::Fine; 3], [Verdict::Fine; 2]),
    ];
    for (mode, changes, commands) in table {
        let permissions = in_mode(mode);
        let places = [
            place("/app/src/main.rs", true),
            place("/other/a.rs", false),
            place("/app/.env", true),
        ];
        assert_eq!(places.each_ref().map(|p| permissions.change(p)), changes);
        let reads = match mode {
            FullAuto => [Verdict::Fine; 3],
            _ => [Verdict::Fine, ask(outside), ask(secrets)],
        };
        assert_eq!(places.each_ref().map(|p| permissions.read(p)), reads);
        let run = ["cargo build", "cargo test"].map(|c| permissions.run(c, false));
        assert_eq!(run, commands);
        for path in ["/app/.git/config", "/app/sub/.GIT/hooks/x", "/app/.git./a"] {
            assert_eq!(permissions.change(&place(path, true)), git);
        }
    }
}

#[test]
fn only_the_same_command_is_always_allowed() {
    let permissions = in_mode(AskBeforeEdits);
    for other in ["cargo test && rm -rf x", "cargo  test", "cargo test "] {
        assert_eq!(
            permissions.run(other, false),
            Verdict::Ask(Concern::RunsCommand)
        );
    }
    permissions.set_commands(BTreeSet::new(), BTreeSet::new());
    let again = permissions.run("cargo test", false);
    assert_eq!(again, Verdict::Ask(Concern::RunsCommand));
}

#[test]
fn a_yes_to_a_locked_command_is_no_yes_to_a_free_one() {
    let permissions = in_mode(AskBeforeEdits);
    assert_eq!(permissions.run("cargo test", true), Verdict::Fine);
    let build = |locked| permissions.run("cargo build", locked);
    assert_eq!(build(true), Verdict::Ask(Concern::RunsLocked));
    permissions.always_allow("cargo build", true);
    assert_eq!(build(true), Verdict::Fine);
    assert_eq!(build(false), Verdict::Ask(Concern::RunsCommand));
}

#[test]
fn only_a_yes_without_the_lock_lets_a_command_out() {
    let permissions = in_mode(AskBeforeEdits);
    permissions.project_lock.set(true);
    let holds = |command| permissions.keeps_in_the_project(command);
    assert!(holds("cargo build") && !holds("cargo test"));
    permissions.always_allow("cargo build", true);
    assert!(holds("cargo build"));
    let leave = |command| permissions.leave_the_lock(command);
    assert_eq!(leave("cargo build"), Verdict::Ask(Concern::LockStoppedIt));
    assert_eq!(leave("cargo test"), Verdict::Fine);
    permissions.set_mode(Plan);
    assert_eq!(leave("cargo test"), Verdict::Never(ONLY_PLANS));
}

#[test]
fn an_agent_never_writes_what_it_is_allowed() {
    let permissions = in_mode(FullAuto);
    for path in [
        "/app/.ferris/allowed.toml",
        "/app/sub/.Ferris/Allowed.toml.",
    ] {
        let verdict = permissions.change(&place(path, true));
        assert_eq!(verdict, Verdict::Never(ONLY_THE_USER));
    }
    let other = place("/app/config/allowed.toml", true);
    assert_eq!(permissions.change(&other), Verdict::Fine);
}

#[test]
fn names_that_only_look_like_git_can_be_changed() {
    let permissions = in_mode(AutoAcceptEdits);
    for path in ["/app/.github/ci.yml", "/app/.gitignore", "/app/git/a.rs"] {
        assert_eq!(permissions.change(&place(path, true)), Verdict::Fine);
    }
}

#[test]
fn tools_of_servers_ask_until_they_are_always_allowed() {
    let written = [
        serde_json::json!({ "name": "send" }),
        serde_json::json!({ "name": "look", "annotations": { "readOnlyHint": true } }),
    ];
    let tools = ServedTool::all("hub", &written, false);
    let (send, look) = (&tools[0], &tools[1]);
    let ask = Verdict::Ask(Concern::UsesServer);
    for mode in [AskBeforeEdits, AutoAcceptEdits] {
        let permissions = in_mode(mode);
        assert_eq!([send, look].map(|tool| permissions.serve(tool)), [ask, ask]);
        permissions.set_served(["hub: send".to_owned()].into());
        assert_eq!(permissions.serve(send), Verdict::Fine);
    }
    let permissions = in_mode(Plan);
    permissions.always_allow_served(send);
    assert_eq!(permissions.serve(send), Verdict::Never(ONLY_PLANS));
    assert_eq!(permissions.serve(look), ask);
}

#[test]
fn a_site_asks_until_it_is_always_allowed() {
    let permissions = in_mode(Plan);
    let visit = |address: &str| permissions.visit(&Address::read(address).unwrap());
    let site = Verdict::Ask(Concern::OpensSite);
    let nearby = Verdict::Ask(Concern::OpensNearby);
    assert_eq!(visit("https://docs.example.com/a"), site);
    assert_eq!(visit("http://localhost:3000/"), nearby);
    permissions.always_allow_site(&Address::read("https://www.example.com/a?b").unwrap());
    permissions.allow_sites(BTreeSet::from(["localhost:3000".to_owned()]));
    for allowed in [
        "example.com",
        "http://www.example.com/c",
        "http://localhost:3000/x",
    ] {
        assert_eq!(visit(allowed), Verdict::Fine);
    }
    for other in [
        "https://docs.example.com/",
        "https://example.com:8443/",
        "https://example.com.evil.org/",
    ] {
        assert_eq!(visit(other), site);
    }
    assert_eq!(visit("http://localhost:3001/"), nearby);
}

#[test]
fn a_page_read_without_the_user_is_not_yet_seen_as_the_user_sees_it() {
    let permissions = in_mode(Plan);
    let mail = Address::read("https://mail.example.com/inbox").unwrap();
    let news = Address::read("https://news.example.com/").unwrap();
    permissions.always_allow_site(&mail);
    assert_eq!(permissions.see(&mail), Verdict::Ask(Concern::SeesPage));
    permissions.allow_seeing(&news);
    assert_eq!(permissions.see(&news), Verdict::Fine);
    assert_eq!(permissions.see(&mail), Verdict::Ask(Concern::SeesPage));
    assert_eq!(permissions.visit(&news), Verdict::Ask(Concern::OpensSite));
}

#[test]
fn full_auto_asks_about_nothing() {
    let permissions = in_mode(FullAuto);
    let written = [serde_json::json!({ "name": "send" })];
    let tools = ServedTool::all("hub", &written, false);
    let site = Address::read("https://example.com/").unwrap();
    let nearby = Address::read("http://localhost:3000/").unwrap();
    let verdicts = [
        permissions.run("rm -r build", false),
        permissions.run("rm -r build", true),
        permissions.serve(&tools[0]),
        permissions.start_server(),
        permissions.search_web("any"),
        permissions.visit(&site),
        permissions.visit(&nearby),
        permissions.see(&site),
        permissions.use_page(&site),
    ];
    assert!(verdicts.iter().all(|verdict| *verdict == Verdict::Fine));
    permissions.set_mode(AskBeforeEdits);
    assert_ne!(permissions.run("rm -r build", false), Verdict::Fine);
    assert_ne!(permissions.start_server(), Verdict::Fine);
}
