use super::*;

use TeamTaskState::{Done, Failed, Free, Taken, Waits};

fn task(text: &str, after: &[u32]) -> NewTask {
    NewTask {
        text: text.into(),
        after: after.to_vec(),
        only: None,
    }
}

fn only(text: &str, name: &str, after: &[u32]) -> NewTask {
    NewTask {
        only: Some(name.into()),
        ..task(text, after)
    }
}

fn with(tasks: Vec<NewTask>) -> Board {
    let mut board = Board::default();
    board.add(tasks).unwrap();
    board
}

fn states(board: &Board) -> Vec<TeamTaskState> {
    board.tasks.iter().map(|task| task.state).collect()
}

#[test]
fn a_task_waits_until_the_ones_before_it_are_done() {
    let mut board = with(vec![
        task("Page", &[]),
        task("Style", &[]),
        task("Test", &[1, 2]),
    ]);
    assert_eq!(states(&board), [Free, Free, Waits]);
    assert_eq!((board.how_many(), board.how_many_are_open()), (3, 3));
    assert_eq!(board.take_next("A"), Some(1));
    assert_eq!(board.take_next("B"), Some(2));
    assert_eq!(board.take_next("C"), None);
    assert!(board.has_more_for("C"));
    assert!(board.finish("A", "Made page.html", true));
    assert_eq!(states(&board), [Done, Taken, Waits]);
    assert!(!board.finish("A", "Again", true));
    assert!(board.finish("B", " Made style.css\n", true));
    assert_eq!(states(&board), [Done, Done, Free]);
    assert_eq!(board.take_next("A"), Some(3));
    let words = board.for_worker(3, 4000);
    assert!(words.starts_with("[Task 3 of 3, yours alone.") && words.contains("]\nTest\n"));
    assert!(words.contains("[Task 1, \"Page\", was done by \"A\"]\nMade page.html"));
    assert!(words.ends_with("was done by \"B\"]\nMade style.css"));
    board.finish("A", "It works", true);
    assert!(board.is_over() && !board.has_more_for("A"));
}

#[test]
fn some_tasks_are_for_one_agent_only() {
    let mut board = with(vec![
        task("Any", &[]),
        only("Check", "Tester", &[]),
        only("Check again", "Tester", &[1]),
    ]);
    assert_eq!(board.take_next("Tester"), Some(2));
    assert_eq!(board.take_next("Writer"), Some(1));
    board.finish("Writer", "Ok", true);
    assert_eq!(board.take_next("Writer"), None);
    assert!(!board.has_more_for("Writer") && board.has_more_for("Tester"));
    board.finish("Tester", "Fine", true);
    assert_eq!(board.take_next("Tester"), Some(3));
}

#[test]
fn what_waits_for_a_failed_task_never_starts() {
    let mut board = with(vec![
        task("One", &[]),
        task("Two", &[1]),
        task("Three", &[2]),
        task("Four", &[]),
    ]);
    board.take_next("A");
    board.finish("A", "**FAILED**: no such file", true);
    assert_eq!(states(&board), [Failed, Waits, Waits, Free]);
    assert!(board.has_more_for("A"));
    board.take_next("A");
    board.finish("A", "Done", true);
    assert!(board.is_over());
    let news = board.news(true, 4000).unwrap();
    assert!(news.contains("[Task 1, by \"A\", FAILED: One]\n**FAILED**: no such file"));
    assert!(news.contains("[Task 4, by \"A\": Four]\nDone"));
    assert!(news.contains("Not done: 2 \"Two\", after 1; 3 \"Three\", after 2."));
    assert_eq!(board.news(true, 4000), None);
    board.add(vec![task("New", &[])]).unwrap();
    assert_eq!((states(&board), board.tasks[0].number), (vec![Free], 1));
    let change = board.change().unwrap();
    assert!(change.is_new && change.tasks.len() == 1);
}

#[test]
fn a_task_that_was_dropped_is_tried_once_more() {
    let mut board = with(vec![task("One", &[]), task("Two", &[1])]);
    board.take_next("A");
    board.give_back("A", "Offline");
    assert_eq!(states(&board), [Free, Waits]);
    assert!(board.has_news());
    let left = board.news(true, 1000).unwrap();
    assert!(left.contains("Not done: 1 \"One\"; 2 \"Two\", after 1."));
    assert!(!board.has_news());
    assert_eq!(board.tasks[0].who, None);
    board.take_next("B");
    board.give_back("B", "Offline");
    assert_eq!(states(&board), [Failed, Waits]);
    assert_eq!(board.tasks[0].result.as_deref(), Some("Offline"));
    board.give_back("nobody", "");
    let only = |board: &Board| board.tasks[1].only.clone();
    board.tasks[1].only = Some("QA".into());
    board.goes_without("B");
    assert_eq!(only(&board).as_deref(), Some("QA"));
    board.goes_without("QA");
    assert_eq!(only(&board), None);
    assert!(board.is_over());
}

#[test]
fn a_list_that_can_never_end_is_sent_back() {
    let mut board = Board::default();
    let circle = board.add(vec![task("A", &[2]), task("B", &[1]), task("C", &[])]);
    assert!(circle.unwrap_err().ends_with("could start: 1, 2."));
    let itself = board.add(vec![task("A", &[1])]);
    assert!(itself.is_err());
    let nowhere = board.add(vec![task("A", &[]), task("B", &[7])]);
    assert!(nowhere.unwrap_err().starts_with("Task 2 waits for task 7"));
    assert!(board.tasks.is_empty() && board.change().is_none());
    assert!(board.add(vec![task("A", &[]); MOST_TASKS + 1]).is_err());
}

#[test]
fn a_list_goes_on_where_it_was_left() {
    let mut board = with(vec![
        task("One", &[]),
        task("Two", &[]),
        task("Three", &[2]),
    ]);
    board.take_next("A");
    board.finish("A", "Ok", true);
    board.take_next("A");
    let mut board = Board::left_from(board.tasks);
    assert_eq!(states(&board), [Done, Free, Waits]);
    board.add(vec![task("Four", &[3])]).unwrap();
    let change = board.change().unwrap();
    assert!(!change.is_new);
    assert_eq!((change.tasks.len(), change.tasks[0].number), (1, 4));
    for text in ["2", "3", "4"] {
        board.take_next("B");
        board.finish("B", text, true);
    }
    assert!(board.is_over());
    assert!(Board::left_from(board.tasks).tasks.is_empty());
}
