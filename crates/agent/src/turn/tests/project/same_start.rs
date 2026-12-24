use crate::context::Budget;
use crate::turn::tests::conversation::user_messages::says;
use crate::turn::tests::project::changing::{Bench, edit, write};
use crate::turn::tests::*;

const LONG: &str = "The page has a title, a menu and a list of news.\n";

fn requests_of_a_piece_of_work(name: &str, budget: Budget) -> Vec<Value> {
    let bench = Bench::new(name, &[AskReply::AllowInSession]);
    bench.folder.write("app/page.txt", &LONG.repeat(12));
    says(&bench.person, 4, 5, "Make the title blue too");
    let tasks = json!({ "tasks": [{ "label": "Change the page", "state": "active" }] });
    let model = FakeModel::start(vec![
        Reply::calls(&["I look first."], &[("list_files", json!({}))]),
        Reply::calls(&[], &[read("page.txt"), read("sum.txt")]),
        Reply::calls(&[], &[("update_tasks", tasks), read("page.txt")]),
        Reply::calls(&[], &[edit("sum.txt", "5", "4")]),
        Reply::calls(&[], &[read("page.txt")]),
        Reply::calls(&[], &[write("new.txt", LONG), read("new.txt")]),
        Reply::answer(&["Done"]),
        Reply::answer(&["All is done"]),
    ]);
    let mut task = bench.task(&model);
    task.model.budget = budget;
    play(&task, &bench.person).unwrap();
    let count = model.requests().len();
    (0..count).map(|request| body(&model, request)).collect()
}

#[test]
fn every_step_starts_like_the_one_before() {
    let asked = requests_of_a_piece_of_work("same-start", Budget::of(120_000));
    assert!(asked.len() >= 7);
    for pair in asked.windows(2) {
        assert_eq!(pair[0]["tools"], pair[1]["tools"]);
        let before = pair[0]["messages"].as_array().unwrap();
        let after = pair[1]["messages"].as_array().unwrap();
        assert!(after.len() > before.len());
        assert_eq!(before[..], after[..before.len()]);
    }
}
