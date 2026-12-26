use serde_json::{Value, json};

use super::*;

fn call(name: &str, input: &Value) -> Call {
    Call {
        id: "1".into(),
        name: name.into(),
        arguments: input.to_string(),
    }
}

fn change(path: &str) -> Call {
    call("edit_file", &json!({ "path": path }))
}

fn after(seen: &[(Call, Done)]) -> Review {
    let mut review = Review::default();
    for (call, done) in seen {
        review.saw(call, done);
    }
    review
}

fn well(call: Call) -> (Call, Done) {
    (call, Done::well("ok"))
}

fn run(command: &str) -> Call {
    call("run_command", &json!({ "command": command }))
}

#[test]
fn small_work_ends_without_a_question() {
    let looked = well(call("read_file", &json!({ "path": "a.js" })));
    for seen in [
        vec![],
        vec![looked.clone()],
        vec![looked, well(change("a.js"))],
        vec![well(change("a.md")), well(change("b.txt"))],
    ] {
        assert_eq!(after(&seen).before_the_end("Done.", true), None);
    }
}

#[test]
fn changes_without_a_check_are_sent_back_once() {
    let two = [well(change("a.js")), well(change("b.js"))];
    let mut review = after(&two);
    let left = review.before_the_end("Done.", true).unwrap();
    assert!(left.contains("since you changed a.js, b.js.") && left.contains("already read"));
    assert_eq!(review.before_the_end("Done.", true), None);
    review.starts_over(false);
    let left = review.before_the_end("Done.", false).unwrap();
    assert!(left.ends_with(FOR_THE_REPORT));

    for check in [
        run("npm test"),
        call("read_file", &json!({ "path": "b.js" })),
        call("see_page", &json!({ "address": "a.html" })),
    ] {
        let seen = [&two[..], &[well(check)]].concat();
        assert_eq!(after(&seen).before_the_end("Done.", true), None);
    }
    let other = well(call("read_file", &json!({ "path": "c.js" })));
    let seen = [&two[..], &[other]].concat();
    assert!(after(&seen).before_the_end("Done.", true).is_some());
}

#[test]
fn a_command_that_failed_is_not_forgotten() {
    let failed = (run("npm test"), Done::badly("Exit code 1"));
    let seen = [well(change("a.js")), failed.clone(), well(change("a.js"))];
    let left = after(&seen).before_the_end("Done.", true).unwrap();
    assert!(left.contains("last ran it: npm test"));
    let seen = [&seen[..], &[well(run("npm test"))]].concat();
    assert_eq!(after(&seen).before_the_end("Done.", true), None);
    assert_eq!(after(&[failed]).before_the_end("Done.", true), None);
}

#[test]
fn open_steps_and_empty_promises_are_noticed() {
    let steps = |state: &str| {
        let input = json!({ "tasks": [
            { "label": "Read", "state": "done" },
            { "label": "Write", "state": state },
        ] });
        well(call("update_tasks", &input))
    };
    let left = after(&[steps("pending")]).before_the_end("Done.", true);
    assert!(left.unwrap().contains("\n  pending: Write\n"));
    for state in ["active", "done"] {
        assert_eq!(after(&[steps(state)]).before_the_end("Done.", true), None);
    }
    let left = after(&[]).before_the_end("I will start the agents:\n", true);
    assert!(left.unwrap().contains("announce"));
}

#[test]
fn the_last_step_is_closed_without_asking_the_model() {
    let review = |states: &[&str]| {
        let label = |state: &&str| json!({ "label": "Write", "state": state });
        let steps: Vec<Value> = states.iter().map(label).collect();
        after(&[well(call("update_tasks", &json!({ "tasks": steps })))])
    };
    let closed = review(&["done", "active"]).closes("It runs.").unwrap();
    assert!(closed.iter().all(|step| step.state == TaskState::Done));
    assert_eq!(review(&["done", "active"]).closes("Which one?"), None);
    assert_eq!(review(&["active", "pending"]).closes("It runs."), None);
    assert_eq!(review(&["done", "done"]).closes("It runs."), None);
    let mut review = review(&["active"]);
    review.starts_over(false);
    assert_eq!(review.closes("It runs."), None);
}

#[test]
fn agents_that_were_asked_for_have_to_start() {
    let mut review = Review::of(true);
    review.saw(&change("sender.ps1"), &Done::well("ok"));
    let left = review.before_the_end("Done.", true).unwrap();
    assert!(left.contains(NO_AGENTS));
    let spawn = call(SPAWN_AGENT, &json!({ "kind": "general" }));
    let script = call(
        WRITE_FILE,
        &json!({ "path": "sender.ps1", "content": "echo 'Agentul 1: salut'" }),
    );
    let mut review = Review::of(true);
    let both = [script.clone(), spawn.clone()];
    assert_eq!(review.holds(&both, false), Holds::Nothing);
    let files = [script.clone()];
    assert_eq!(review.holds(&files, false), Holds::Files);
    assert_eq!(review.holds(&files, false), Holds::Nothing);
    assert!(Holds::Files.instead_of(&script).is_some());
    assert!(Holds::Files.instead_of(&spawn).is_none());
    let page = [call(WRITE_FILE, &json!({ "path": "index.html" }))];
    assert_eq!(Review::of(true).holds(&page, false), Holds::Nothing);
    assert!(Holds::Files.instead_of(&page[0]).is_none());
    assert_eq!(Review::of(false).holds(&files, false), Holds::Nothing);
    let mut review = Review::of(true);
    review.saw(&spawn, &Done::badly("No"));
    assert!(review.before_the_end("Done.", true).is_some());
    review.starts_over(true);
    review.saw(&spawn, &Done::well("It is at work now"));
    assert_eq!(review.before_the_end("Done.", true), None);
}

#[test]
fn in_plan_mode_the_plan_comes_before_the_agents() {
    let spawn = [call(SPAWN_AGENT, &json!({ "kind": "explore" }))];
    let mut review = Review::of(true);
    assert_eq!(review.holds(&spawn, true), Holds::Agents);
    assert!(Holds::Agents.instead_of(&spawn[0]).is_some());
    assert_eq!(review.holds(&spawn, true), Holds::Nothing);
    review.saw(&spawn[0], &Done::well("It is at work now"));
    let left = review.before_the_end("Done.", true).unwrap();
    assert!(left.contains(NO_AGENTS));
    assert_eq!(Review::of(false).holds(&spawn, true), Holds::Nothing);
}

#[test]
fn the_user_has_the_last_word() {
    let steps = json!({ "tasks": [{ "label": "Write", "state": "pending" }] });
    let steps = well(call("update_tasks", &steps));
    let asks = after(std::slice::from_ref(&steps)).before_the_end("Blue or red?", true);
    assert_eq!(asks, None);
    let mut denied = Done::badly("The user didn't allow this.");
    denied.refused = true;
    let seen = [steps, (run("npm test"), denied)];
    assert_eq!(after(&seen).before_the_end("I stopped.", true), None);
}
