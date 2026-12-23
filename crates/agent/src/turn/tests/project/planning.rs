use common::{PermissionMode, ToolCall, ToolOutput};

use crate::turn::tests::project::changing::{Bench, edit, write};
use crate::turn::tests::*;

const PLAN: &str = "# Fix the sum\n\n1. Write 4 in `sum.txt`";

fn propose(plan: &str) -> (&'static str, Value) {
    ("propose_plan", json!({ "plan": plan }))
}

fn planning(name: &str, replies: &[AskReply]) -> Bench {
    let bench = Bench::new(name, replies);
    bench.kit.permissions.set_mode(PermissionMode::Plan);
    bench
}

fn plans(bench: &Bench) -> Vec<ToolCall> {
    let seen = bench.person.seen().into_iter();
    let calls = seen.filter_map(|progress| match progress {
        Progress::ToolStarted(call) | Progress::ToolChanged(call) => Some(call),
        _ => None,
    });
    calls.filter(|call| call.kind == ToolKind::Plan).collect()
}

#[test]
fn a_yes_to_the_plan_opens_the_way_to_the_work() {
    let bench = planning("plan-yes", &[AskReply::AllowInSession]);
    let model = FakeModel::start(vec![
        Reply::calls(&[], &[read("sum.txt")]),
        Reply::calls(&[], &[propose(PLAN)]),
        Reply::calls(&[], &[edit("sum.txt", "5", "4")]),
        Reply::answer(&["Done"]),
    ]);
    play(&bench.task(&model), &bench.person).unwrap();
    assert_eq!(bench.text("app/sum.txt").as_deref(), Some("2 + 2 = 4\n"));
    assert_eq!(bench.person.asked.lock().unwrap()[..], [AskAbout::Plan]);
    let mode = bench.kit.permissions.mode();
    assert_eq!(mode, PermissionMode::AutoAcceptEdits);

    let [asked, settled] = &plans(&bench)[..] else {
        panic!("the plan is shown, then settled");
    };
    assert_eq!(asked.target, "Fix the sum");
    assert_eq!(asked.output, ToolOutput::Markdown(PLAN.into()));
    let statuses = (asked.status, settled.status);
    assert_eq!(statuses, (ToolStatus::Waiting, ToolStatus::Passed));

    let tools = |request: usize| body(&model, request)["tools"].to_string();
    assert!(tools(1).contains("propose_plan") && !tools(1).contains("edit_file"));
    assert!(tools(2).contains("edit_file") && !tools(2).contains("propose_plan"));
}

#[test]
fn a_careful_yes_still_asks_before_each_edit() {
    let bench = planning("plan-careful", &[AskReply::AllowOnce, AskReply::AllowOnce]);
    let results = bench.work(&[propose(PLAN), write("a.txt", "a")]);
    assert!(results.iter().all(|(_, failed)| !failed));
    let asked = bench.person.asked.lock().unwrap();
    assert!(matches!(
        asked[..],
        [AskAbout::Plan, AskAbout::Permission(_)]
    ));
    let mode = bench.kit.permissions.mode();
    assert_eq!(mode, PermissionMode::AskBeforeEdits);
}

#[test]
fn a_no_keeps_planning() {
    let why = Some(" use 2 + 3 instead ".into());
    let replies = [AskReply::Deny { why }, AskReply::Deny { why: None }];
    let bench = planning("plan-no", &replies);
    let results = bench.work(&[propose(PLAN), propose("Another"), write("a.txt", "a")]);
    assert!(results.iter().all(|(_, failed)| *failed));
    assert!(results[0].0.contains("said: use 2 + 3 instead\n"));
    assert!(results[1].0.contains("Don't propose it again"));
    assert_eq!(bench.text("app/a.txt"), None);
    assert!(bench.kit.permissions.only_plans());
    let denied = plans(&bench)
        .iter()
        .filter(|p| p.status == ToolStatus::Denied)
        .count();
    assert_eq!(denied, 2);
}

#[test]
fn there_is_nothing_to_approve_outside_plan_mode() {
    let bench = Bench::new("plan-off", &[]);
    let results = bench.work(&[propose(PLAN)]);
    assert!(results[0].1 && results[0].0.contains("nothing to approve"));
    assert!(plans(&bench).is_empty());
}
