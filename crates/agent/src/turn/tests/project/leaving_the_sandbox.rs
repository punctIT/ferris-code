use Concern::{LockStoppedIt, RunsCommand, RunsLocked};
use common::PermissionMode;
use sandbox::{Reach, is_possible};

use crate::project::commands::tests::words::{KEPT_OUT, WRITE_OUTSIDE};
use crate::turn::tests::project::changing::{Bench, command};
use crate::turn::tests::*;

const NEW: &str = "other/new.txt";
const TASKS: &str = "app/.vscode/tasks.json";
const CHANGE_TASKS: &str = "echo changed > .vscode/tasks.json";

fn locked(name: &str, replies: &[AskReply]) -> Option<Bench> {
    is_possible().then(|| {
        let bench = Bench::new(name, replies);
        bench.kit.permissions.in_sandbox.set(true);
        bench
    })
}

fn concerns(bench: &Bench) -> Vec<Concern> {
    bench.asked().iter().map(|asked| asked.concern).collect()
}

fn outside(text: &str) -> (&'static str, Value) {
    (
        "run_command",
        json!({ "command": text, "needs": "outside" }),
    )
}

#[test]
fn what_the_lock_stops_runs_without_it_after_a_yes() {
    let yes = [AskReply::AllowOnce, AskReply::AllowOnce];
    let Some(bench) = locked("lock-yes", &yes) else {
        return;
    };
    let results = bench.work(&[command(WRITE_OUTSIDE)]);
    assert!(results[0].0.starts_with("Exit code 0") && !results[0].1);
    assert!(bench.text(NEW).is_some());
    assert_eq!(concerns(&bench), [RunsLocked, LockStoppedIt]);
    let asked = bench.asked();
    assert_eq!(asked[1].target, WRITE_OUTSIDE);
    let ToolOutput::Text(wrote) = &asked[1].preview else {
        panic!("what it wrote isn't shown");
    };
    assert!(!wrote.is_empty() && !wrote.iter().any(|line| line.contains("CategoryInfo")));
    let statuses: Vec<ToolStatus> = bench.person.tools().iter().map(|t| t.2).collect();
    assert_eq!(statuses, [ToolStatus::Waiting, ToolStatus::Passed]);
}

#[test]
fn what_would_start_programs_later_changes_only_after_a_yes() {
    let why = None;
    let replies = [AskReply::AllowAlways, AskReply::Deny { why }];
    let Some(bench) = locked("lock-tasks", &replies) else {
        return;
    };
    bench.folder.write(TASKS, "mine");
    let results = bench.work(&[command(CHANGE_TASKS)]);
    assert!(results[0].1);
    assert_eq!(bench.text(TASKS).as_deref(), Some("mine"));
    assert_eq!(concerns(&bench), [RunsLocked, LockStoppedIt]);
}

#[test]
fn a_yes_for_good_is_not_asked_for_again() {
    let yes = [AskReply::AllowAlways, AskReply::AllowAlways];
    let Some(bench) = locked("lock-always", &yes) else {
        return;
    };
    let same = command(WRITE_OUTSIDE);
    let results = bench.work(&[same.clone(), same.clone(), same]);
    assert!(results.iter().all(|(_, failed)| !failed));
    assert_eq!(concerns(&bench), [RunsLocked, LockStoppedIt]);
}

#[test]
fn a_no_is_told_and_not_asked_for_again() {
    let why = Some("leave that folder alone".to_owned());
    let replies = [AskReply::AllowAlways, AskReply::Deny { why }];
    let Some(bench) = locked("lock-no", &replies) else {
        return;
    };
    let results = bench.work(&[command(WRITE_OUTSIDE), command(WRITE_OUTSIDE)]);
    assert!(results[0].0.contains("said no") && results[0].0.contains("leave that folder alone"));
    assert!(results[1].0.contains("said no"));
    for (told, failed) in &results {
        assert!(*failed && !told.contains("with needs"), "{told}");
    }
    assert!(bench.text(NEW).is_none());
    assert_eq!(concerns(&bench), [RunsLocked, LockStoppedIt]);
}

#[test]
fn what_already_has_a_yes_without_the_lock_never_starts_in_it() {
    let Some(bench) = locked("lock-known", &[]) else {
        return;
    };
    bench
        .kit
        .permissions
        .always_allow(WRITE_OUTSIDE, Reach::Everything);
    let results = bench.work(&[command(WRITE_OUTSIDE)]);
    assert!(!results[0].1 && bench.text(NEW).is_some());
}

#[test]
fn an_agent_can_still_say_so_itself() {
    let Some(bench) = locked("lock-itself", &[AskReply::AllowOnce]) else {
        return;
    };
    let results = bench.work(&[outside(WRITE_OUTSIDE)]);
    assert!(!results[0].1);
    assert_eq!(concerns(&bench), [RunsCommand]);
}

#[test]
fn in_full_auto_only_the_agent_leaves_the_lock() {
    let Some(bench) = locked("lock-full-auto", &[]) else {
        return;
    };
    bench.kit.permissions.set_mode(PermissionMode::FullAuto);
    let results = bench.work(&[command(WRITE_OUTSIDE), outside(WRITE_OUTSIDE)]);
    assert!(results[0].1 && results[0].0.contains("again with needs"));
    assert!(!results[1].1);
}

#[test]
fn a_server_the_lock_stops_starts_again_without_it() {
    let yes = [AskReply::AllowOnce, AskReply::AllowOnce];
    let Some(bench) = locked("lock-background", &yes) else {
        return;
    };
    let server = json!({ "command": KEPT_OUT, "background": true, "seconds": 20 });
    let results = bench.work(&[("run_command", server)]);
    let told = &results[0].0;
    assert!(
        told.contains("as process 1") && !told.contains("limit"),
        "{told}"
    );
    assert_eq!(concerns(&bench), [RunsLocked, LockStoppedIt]);
    assert_eq!(bench.kit.commands.list().len(), 1);
    assert!(bench.text(NEW).is_some());
}
