use super::*;
use PermissionMode::{AskBeforeEdits, AutoAcceptEdits, Plan};

fn place(path: &str, inside: bool) -> Place {
    Place {
        path: path.into(),
        inside,
    }
}

fn in_mode(mode: PermissionMode) -> Permissions {
    let permissions = Permissions::default();
    permissions.set_mode(mode);
    permissions.always_allow("cargo test");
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
    ];
    for (mode, changes, commands) in table {
        let permissions = in_mode(mode);
        let places = [
            place("/app/src/main.rs", true),
            place("/other/a.rs", false),
            place("/app/.env", true),
        ];
        assert_eq!(places.each_ref().map(|p| permissions.change(p)), changes);
        let reads = [Verdict::Fine, ask(outside), ask(secrets)];
        assert_eq!(places.each_ref().map(|p| permissions.read(p)), reads);
        let run = ["cargo build", "cargo test"].map(|c| permissions.run(c));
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
        assert_eq!(permissions.run(other), Verdict::Ask(Concern::RunsCommand));
    }
    permissions.set_commands(BTreeSet::new());
    let again = permissions.run("cargo test");
    assert_eq!(again, Verdict::Ask(Concern::RunsCommand));
}

#[test]
fn names_that_only_look_like_git_can_be_changed() {
    let permissions = in_mode(AutoAcceptEdits);
    for path in ["/app/.github/ci.yml", "/app/.gitignore", "/app/git/a.rs"] {
        assert_eq!(permissions.change(&place(path, true)), Verdict::Fine);
    }
}
