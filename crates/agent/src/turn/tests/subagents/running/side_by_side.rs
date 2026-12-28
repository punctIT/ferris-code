use crate::turn::tests::subagents::running::*;

fn parts(count: usize) -> Vec<String> {
    (1..=count).map(|i| format!("Part {i}.")).collect()
}

fn most_together(person: &Person) -> (usize, usize) {
    let together = person.crew.together.lock().unwrap();
    let all = together.iter().map(|(all, _)| *all).max();
    let changing = together.iter().map(|(_, changing)| *changing).max();
    (all.unwrap_or_default(), changing.unwrap_or_default())
}

#[test]
fn agents_sent_together_work_side_by_side_whatever_the_limit() {
    let seats = agents_at_once();
    for (name, count) in [("agents-few", 6), ("agents-many", 10)] {
        let together = count.min(seats);
        let bench = Bench::new(name, &[]);
        let tasks = parts(count);
        let kinds = ["general", "explore"].iter().cycle();
        let errands: Vec<_> = kinds.zip(&tasks).map(|(kind, t)| errand(kind, t)).collect();
        let model = FakeModel::start(vec![
            Reply::calls(&[], &errands).header(GROQ_FREE),
            Reply::answer(&["Together"]),
        ]);
        for task in &tasks {
            slowly(&model, task, 25);
        }
        play(&leading(&bench, &model), &bench.person).unwrap();
        let (all, changing) = most_together(&bench.person);
        assert_eq!(all, together);
        assert!((together / 2..=count / 2).contains(&changing), "{changing}");
        let expected: Vec<_> = tasks
            .iter()
            .map(|t| (format!("{t} is done"), false))
            .collect();
        assert_eq!(results(&bench.person), expected);
        assert!(reports(&bench.person).is_empty());
        assert_eq!(model.requests().len(), count + 2);
    }
}

#[test]
fn agents_sent_one_after_another_work_side_by_side_too() {
    let bench = Bench::new("agents-in-turn", &[]);
    let tasks = parts(3);
    let mut replies: Vec<_> = tasks
        .iter()
        .map(|task| Reply::calls(&[], &[errand("general", task)]))
        .collect();
    replies.push(Reply::answer(&["All three work"]));
    replies.push(Reply::answer(&["All done"]));
    let model = FakeModel::start(replies);
    for task in &tasks {
        slowly(&model, task, 150);
    }
    let outcome = play(&leading(&bench, &model), &bench.person).unwrap();
    assert_eq!(outcome.said, "All done");
    assert_eq!(most_together(&bench.person), (3, 3));
    assert_eq!(model.requests().len(), 8);
    let [report] = &reports(&bench.person)[..] else {
        panic!("one message with every report");
    };
    assert!(
        tasks
            .iter()
            .all(|t| report.contains(&format!("{t} is done")))
    );
    assert!(!report.contains("Still at work"));
}

#[test]
fn another_agent_starts_beside_the_first_when_the_user_asks_for_it() {
    let bench = Bench::new("agents-joined", &[]);
    let tasks = parts(2);
    says(&bench.person, 2, 1, "Start the second one too");
    let model = FakeModel::start(vec![
        Reply::calls(&[], &[errand("general", &tasks[0])]),
        Reply::answer(&["It works"]),
        Reply::calls(&[], &[errand("general", &tasks[1])]),
        Reply::answer(&["Both work"]),
        Reply::answer(&["Both are done"]),
    ]);
    slowly(&model, &tasks[0], 300);
    slowly(&model, &tasks[1], 100);
    let outcome = play(&leading(&bench, &model), &bench.person).unwrap();
    assert_eq!(outcome.said, "Both are done");
    assert_eq!(most_together(&bench.person), (2, 2));
    let hired = bench.person.crew.hired.lock().unwrap();
    let ended = |a: &Assistant| matches!(&*a.result.lock().unwrap(), Some(Ok(_)));
    assert!(hired.len() == 2 && hired.iter().all(ended));
    assert_eq!(asked_of(&model, &tasks[0]).len(), 1);
    assert_eq!(reports(&bench.person).len(), 1);
}

#[test]
fn words_are_heard_while_many_agents_work() {
    let bench = Bench::new("agents-heard", &[]);
    let tasks = parts(2);
    says(&bench.person, 1, 1, "Which color?");
    let errands: Vec<_> = tasks.iter().map(|t| errand("explore", t)).collect();
    let model = FakeModel::start(vec![
        Reply::calls(&[], &errands),
        Reply::answer(&["Blue"]),
        Reply::answer(&["Seen"]),
    ]);
    slowly(&model, &tasks[0], 5);
    slowly(&model, &tasks[1], 300);
    play(&leading(&bench, &model), &bench.person).unwrap();
    let results = results(&bench.person);
    assert!(results.len() == 2 && results[1].0.starts_with(AT_WORK));
    let said = bench.person.seen().into_iter();
    let order: Vec<_> = said
        .filter_map(|progress| match progress {
            Progress::Said(ChatMessage::Assistant { content, calls, .. }) if calls.is_empty() => {
                Some(content)
            }
            Progress::Completed(_) => Some("The user".into()),
            Progress::Waiting => Some("Waits".into()),
            _ => None,
        })
        .collect();
    assert_eq!(order, ["Waits", "The user", "Blue", "Waits", "Seen"]);
}

#[test]
fn one_request_starts_as_many_as_it_needs() {
    let bench = Bench::new("agent-crowd", &[]);
    let many: Vec<_> = (1..=14)
        .map(|i| errand("explore", &format!("Part {i}")))
        .collect();
    let mut replies = vec![Reply::calls(&[], &many)];
    replies.extend((1..=15).map(|_| Reply::answer(&["Seen"])));
    let model = FakeModel::start(replies);
    play(&leading(&bench, &model), &bench.person).unwrap();
    assert_eq!(bench.person.crew.hired.lock().unwrap().len(), 14);
    let results = results(&bench.person);
    assert!(results.len() == 14 && results.iter().all(|(_, failed)| !failed));
}
