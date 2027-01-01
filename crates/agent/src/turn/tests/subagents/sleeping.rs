use sandbox::Reach;

use crate::project::commands::{Nature, Owner, Running};
use crate::turn::tests::project::changing::Bench;
use crate::turn::tests::subagents::running::*;
use crate::turn::tests::*;

#[test]
fn everyone_sleeps_while_an_agent_waits_for_its_build() {
    let bench = Bench::new("agent-sleeps", &[AskReply::AllowOnce]);
    let task = "Build it";
    let build = json!({
        "command": "echo begun; sleep 3; echo built", "background": "work", "seconds": 1,
    });
    let model = FakeModel::start(vec![
        Reply::calls(&[], &[errand("general", task)]),
        Reply::answer(&["It is on its way"]),
        Reply::answer(&["All built"]),
    ]);
    model.reply_to(
        &asked_to(task),
        Reply::calls(&[], &[("run_command", build)]),
    );
    model.reply_to(&asked_to(task), Reply::answer(&["It builds"]));
    model.reply_to(&asked_to(task), Reply::answer(&["The build is done"]));
    let outcome = play(&leading(&bench, &model), &bench.person).unwrap();
    assert_eq!((outcome.said.as_str(), outcome.halt), ("All built", None));
    let its = asked_of(&model, task);
    assert_eq!((its.len(), model.requests().len()), (3, 6));
    assert!(
        body(&model, its[2])
            .to_string()
            .contains("Process 1 ended after")
    );
    let [report] = &reports(&bench.person)[..] else {
        panic!("one report");
    };
    assert!(report.ends_with("The build is done"), "{report}");
}

#[test]
fn what_an_agent_leaves_running_holds_nobody_but_its_end_is_told() {
    let bench = Bench::new("agent-leaves", &[]);
    let commands = &bench.kit.commands;
    let start = |text: &str, who: usize| {
        let folder = bench.folder.path();
        let running = Running::start(text, folder, Reach::Everything).unwrap();
        let nature = Nature::Work;
        commands.keep(text, running, Owner { who, nature })
    };
    runtime().block_on(async {
        let (long, short) = (start("sleep 60", 2), start("echo built", 2));
        assert!(commands.is_awaited(2) && !commands.is_awaited(0));
        commands.take_over(2, 0);
        assert!(!commands.is_awaited(2) && !commands.is_awaited(0));
        commands.look(short).unwrap().running.ended().await;
        assert!(commands.ended(2).is_empty());
        let told: Vec<_> = commands.ended(0).iter().map(|ended| ended.id).collect();
        assert_eq!(told, [short]);
        assert!(commands.ended(0).is_empty());
        commands.stop(long);
    });
}
