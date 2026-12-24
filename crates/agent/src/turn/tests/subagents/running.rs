use std::future::pending;

use common::{PermissionMode, SubagentKind};
use tokio::sync::Notify;

use crate::fake::TestFolder;
use crate::machine::agents_at_once;
use crate::project::files::Seen;
use crate::provider::Thought;
use crate::subagent::{Crew as Members, OwnAgents};
use crate::turn::tests::conversation::user_messages::says;
use crate::turn::tests::project::changing::{Bench, edit};
use crate::turn::tests::*;

const GROQ_FREE: &str = "x-ratelimit-limit-tokens: 8000";
const AT_WORK: &str = "It is at work now";

#[derive(Default)]
pub(in crate::turn::tests) struct Crew {
    pub(in crate::turn::tests) hired: Mutex<Vec<Assistant>>,
    working: Mutex<Vec<SubagentKind>>,
    together: Mutex<Vec<(usize, usize)>>,
    pub(in crate::turn::tests) stopped: Mutex<Vec<String>>,
    pub(in crate::turn::tests) back: Mutex<Vec<String>>,
    models: Mutex<Vec<(SubagentKind, Option<Model>)>>,
}

#[derive(Clone)]
pub(in crate::turn::tests) struct Assistant {
    errand: Errand,
    model: Option<Model>,
    boss: Person,
    pub(in crate::turn::tests) seen: Arc<Mutex<Vec<Progress>>>,
    stop: Arc<Notify>,
    result: Arc<Mutex<Option<Result<Outcome, Failure>>>>,
    files: Arc<Seen>,
    pub(in crate::turn::tests) says: Arc<Mutex<VecDeque<String>>>,
}

impl Assistant {
    pub(in crate::turn::tests) fn title(&self) -> &str {
        &self.errand.title
    }

    pub(in crate::turn::tests) fn hire(errand: &Errand, boss: &Person) -> Result<Self, String> {
        let models = boss.crew.models.lock().unwrap();
        let mut models = models.iter().filter(|(kind, _)| *kind == errand.kind);
        let model = match models.next() {
            Some((_, None)) => return Err("This model is away.".into()),
            Some((_, model)) => model.clone(),
            None => None,
        };
        let assistant = Self {
            errand: errand.clone(),
            model,
            boss: boss.clone(),
            seen: Arc::default(),
            stop: Arc::default(),
            result: Arc::default(),
            files: Arc::default(),
            says: Arc::default(),
        };
        let stopped = boss.crew.stopped.lock().unwrap();
        if stopped.contains(&errand.title) {
            assistant.stop.notify_one();
        }
        boss.crew.hired.lock().unwrap().push(assistant.clone());
        Ok(assistant)
    }

    pub(in crate::turn::tests) fn called_back(
        title: &str,
        boss: &Person,
    ) -> Result<Former<Self>, String> {
        let hired = boss.crew.hired.lock().unwrap();
        let known = hired.iter().find(|a| a.errand.title == title);
        let helper = known.cloned().ok_or("Nobody has this name.")?;
        boss.crew.back.lock().unwrap().push(title.into());
        let mut history = vec![ChatMessage::user(&helper.errand.task)];
        let seen = helper.seen.lock().unwrap().clone().into_iter();
        history.extend(seen.filter_map(|progress| match progress {
            Progress::Said(message) | Progress::Completed(message) => Some(message),
            _ => None,
        }));
        Ok(Former {
            kind: helper.errand.kind.clone(),
            helper,
            history,
        })
    }
}

impl Host for Assistant {
    type Helper = Self;

    fn report(&self, progress: Progress) {
        self.seen.lock().unwrap().push(progress);
    }

    async fn ask(&self, about: AskAbout) -> AskReply {
        self.boss.ask(about).await
    }

    async fn helper(&self, _: &Errand) -> Result<Self, String> {
        panic!("an agent never starts another one")
    }

    async fn call_back(&self, _: &str) -> Result<Former<Self>, String> {
        panic!("an agent never calls another one back by itself")
    }

    async fn wanted(&self) -> String {
        pending().await
    }

    async fn words(&self) -> Option<Words> {
        let text = self.says.lock().unwrap().pop_front()?;
        Some(Words {
            turn: 900,
            text,
            pictures: Vec::new(),
        })
    }

    async fn called(&self, _: Attention) {
        if self.says.lock().unwrap().is_empty() {
            pending().await
        }
    }

    async fn page(&self, _: PageWish) -> Result<PageSeen, String> {
        panic!("an agent never looks at the panel")
    }
}

impl Helper for Assistant {
    fn model(&self) -> Option<&Model> {
        self.model.as_ref()
    }

    fn seen(&self) -> Arc<Seen> {
        self.files.clone()
    }

    fn begins(&self) {
        let crew = &self.boss.crew;
        let mut working = crew.working.lock().unwrap();
        working.push(self.errand.kind.clone());
        let changing = working.iter().filter(|k| **k == SubagentKind::General);
        let now = (working.len(), changing.count());
        crew.together.lock().unwrap().push(now);
    }

    async fn stopped(&self) {
        self.stop.notified().await;
    }

    fn finished(&self, result: Result<Outcome, Failure>) {
        let mut working = self.boss.crew.working.lock().unwrap();
        let place = working.iter().position(|kind| *kind == self.errand.kind);
        working.remove(place.unwrap());
        *self.result.lock().unwrap() = Some(result);
    }
}

pub(in crate::turn::tests) fn errand(kind: &str, task: &str) -> (&'static str, Value) {
    (
        "spawn_agent",
        json!({ "kind": kind, "title": task, "task": task }),
    )
}

pub(in crate::turn::tests) fn asked_to(task: &str) -> String {
    format!("\"content\":\"{task}")
}

pub(in crate::turn::tests) fn leading(bench: &Bench, model: &FakeModel) -> Task {
    leading_with(bench, model, OwnAgents::default())
}

pub(in crate::turn::tests) fn leading_with(
    bench: &Bench,
    model: &FakeModel,
    own: OwnAgents,
) -> Task {
    let mut task = bench.task(model);
    let crew = Members::new(None, Some("Use tabs."), own);
    task.tools = task.tools.map(|tools| tools.leading(crew));
    task
}

pub(in crate::turn::tests) fn results(person: &Person) -> Vec<(String, bool)> {
    let said = person.seen().into_iter();
    let results = said.filter_map(|progress| match progress {
        Progress::Said(ChatMessage::Tool {
            content, failed, ..
        }) => Some((content, failed)),
        _ => None,
    });
    results.collect()
}

pub(in crate::turn::tests) fn reports(person: &Person) -> Vec<String> {
    let said = person.seen().into_iter();
    let reports = said.filter_map(|progress| match progress {
        Progress::Said(ChatMessage::Report { content }) => Some(content),
        _ => None,
    });
    reports.collect()
}

pub(in crate::turn::tests) fn asked_of(model: &FakeModel, task: &str) -> Vec<usize> {
    let requests = model.requests().into_iter().enumerate();
    let of_it = requests.filter(|(_, asked)| asked.body.contains(&asked_to(task)));
    of_it.map(|(place, _)| place).collect()
}

pub(in crate::turn::tests) fn tools_in(model: &FakeModel, request: usize) -> Vec<String> {
    let body = body(model, request);
    let tools = body["tools"].as_array().unwrap().iter();
    let names = tools.map(|tool| tool["function"]["name"].as_str().unwrap().to_owned());
    names.collect()
}

#[test]
fn only_the_report_of_an_agent_comes_back() {
    let bench = Bench::new("agent-explore", &[]);
    let task = "Find the sum";
    let model = FakeModel::start(vec![
        Reply::calls(&[], &[errand("explore", task)]),
        Reply::answer(&["It looks"]),
        Reply::answer(&["Found"]),
    ]);
    model.reply_to(
        &asked_to(task),
        Reply::calls(&["Reading"], &[read("sum.txt")]),
    );
    model.reply_to(&asked_to(task), Reply::answer(&["It is in sum.txt:1"]));
    let outcome = play(&leading(&bench, &model), &bench.person).unwrap();
    assert_eq!((outcome.said.as_str(), outcome.halt), ("Found", None));
    let [(started, false)] = &results(&bench.person)[..] else {
        panic!("one result");
    };
    assert!(started.starts_with(AT_WORK));
    let [report] = &reports(&bench.person)[..] else {
        panic!("one report");
    };
    assert!(report.contains("not from the user"));
    assert!(report.ends_with("[Report of \"Find the sum\"]\nIt is in sum.txt:1"));

    let looking = [
        "list_files",
        "search",
        "read_file",
        "read_web_page",
        "tell_agent",
    ];
    let its = asked_of(&model, task);
    assert_eq!(its.len(), 2);
    assert_eq!(tools_in(&model, its[0]), looking);
    assert!(tools_in(&model, 0).contains(&"spawn_agent".into()));
    let sent = body(&model, its[0])["messages"].clone();
    assert_eq!(sent.as_array().unwrap().len(), 2);
    assert_eq!(sent[1]["content"], task);
    let last = body(&model, 4)["messages"].clone();
    let last = last.as_array().unwrap();
    assert_eq!(last.last().unwrap()["role"], "user");
    assert_eq!(last.last().unwrap()["content"], report.as_str());
    assert!(!last.iter().any(|m| m.to_string().contains("2 + 2")));

    let hired = bench.person.crew.hired.lock().unwrap();
    let seen = hired[0].seen.lock().unwrap();
    let used = seen.iter().filter(|p| matches!(p, Progress::Used(_)));
    assert_eq!(used.count(), 2);
    assert!(matches!(&*hired[0].result.lock().unwrap(), Some(Ok(_))));
}

#[test]
fn an_agent_has_only_its_own_tools() {
    let bench = Bench::new("agent-tools", &[]);
    let model = FakeModel::start(vec![
        Reply::calls(&[], &[errand("explore", "Look")]),
        Reply::answer(&["It looks"]),
        Reply::answer(&["Ok"]),
    ]);
    let tries = [
        edit("sum.txt", "5", "4"),
        errand("general", "Do it"),
        errand("general", "Do it too"),
    ];
    model.reply_to(&asked_to("Look"), Reply::calls(&[], &tries));
    model.reply_to(&asked_to("Look"), Reply::answer(&["Nothing"]));
    play(&leading(&bench, &model), &bench.person).unwrap();
    assert_eq!(bench.text("app/sum.txt").as_deref(), Some("2 + 2 = 5\n"));
    let last = asked_of(&model, "Look")[1];
    let said = body(&model, last)["messages"].to_string();
    assert!(said.contains("There is no tool named edit_file."));
    assert_eq!(
        said.matches("There is no tool named spawn_agent.").count(),
        2
    );
    assert_eq!(bench.person.crew.hired.lock().unwrap().len(), 1);
}

#[test]
fn an_agent_that_changes_files_asks_like_everyone_else() {
    let bench = Bench::new("agent-general", &[AskReply::AllowOnce]);
    let task = "Fix the sum";
    let model = FakeModel::start(vec![
        Reply::calls(&[], &[errand("general", task)]),
        Reply::answer(&["It fixes it"]),
        Reply::calls(&[], &[edit("sum.txt", "4", "3")]),
        Reply::answer(&["Ok"]),
    ]);
    let changes = [read("sum.txt"), edit("sum.txt", "5", "4")];
    model.reply_to(&asked_to(task), Reply::calls(&[], &changes));
    model.reply_to(&asked_to(task), Reply::answer(&["Fixed"]));
    play(&leading(&bench, &model), &bench.person).unwrap();
    assert_eq!(bench.text("app/sum.txt").as_deref(), Some("2 + 2 = 4\n"));
    assert_eq!(bench.asked().len(), 1);
    let first = asked_of(&model, task)[0];
    let brief = body(&model, first)["messages"][0]["content"].to_string();
    assert!(brief.contains("Change only") && brief.contains("Use tabs."));
    let [_, own] = &results(&bench.person)[..] else {
        panic!("an agent and an edit");
    };
    assert!(reports(&bench.person)[0].ends_with("\nFixed"));
    assert!(own.1 && own.0.contains("Read this file"));
    assert_eq!(bench.kit.journal.turns(), [(1, 1)]);
}

fn parts(count: usize) -> Vec<String> {
    (1..=count).map(|i| format!("Part {i}.")).collect()
}

pub(in crate::turn::tests) fn slowly(model: &FakeModel, task: &str, pause: u64) {
    let words = [task, " is", " done"];
    let reply = Reply::answer(&words).slowly(Duration::from_millis(pause));
    model.reply_to(&asked_to(task), reply);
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
fn a_report_is_kept_even_when_the_main_agent_fails() {
    let bench = Bench::new("agent-outlives", &[]);
    let model = FakeModel::start(vec![
        Reply::calls(&[], &[errand("explore", "Look.")]),
        Reply::status(401, "{}"),
    ]);
    slowly(&model, "Look.", 30);
    let result = play(&leading(&bench, &model), &bench.person);
    assert_eq!(result, Err(Failure::KeyRejected));
    assert!(reports(&bench.person)[0].ends_with("Look. is done"));
}

#[test]
fn an_agent_can_work_with_another_model_than_the_one_who_sent_it() {
    let bench = Bench::new("agent-models", &[]);
    let model = FakeModel::start(vec![
        Reply::calls(
            &[],
            &[
                errand("explore", "Look here"),
                errand("general", "Look there"),
                errand("explore", "Look everywhere"),
            ],
        ),
        Reply::answer(&["Seen"]),
    ]);
    let elsewhere = FakeModel::start(Vec::new());
    elsewhere.reply_to(&asked_to("Look here"), Reply::answer(&["Here"]));
    elsewhere.reply_to(&asked_to("Look everywhere"), Reply::answer(&["There"]));
    let task = leading(&bench, &model);
    let mut other = task.model.clone();
    other.endpoint.base_url = elsewhere.url();
    other.endpoint.key = Some(Key::new("key_of_the_other"));
    other.name = "gemini-4-neon".into();
    other.thought = Some(Thought::Off);
    let kinds = [
        (SubagentKind::Explore, Some(other)),
        (SubagentKind::General, None),
    ];
    *bench.person.crew.models.lock().unwrap() = kinds.into();
    let outcome = play(&task, &bench.person).unwrap();
    assert_eq!(outcome.said, "Seen");
    assert_eq!(
        results(&bench.person),
        [
            ("Here".into(), false),
            ("This model is away.".into(), true),
            ("There".into(), false)
        ]
    );
    assert_eq!(model.requests().len(), 2);
    let requests = elsewhere.requests();
    assert_eq!(requests.len(), 2);
    for (i, request) in requests.iter().enumerate() {
        assert!(!request.body.contains("claude-opus-5-6"));
        assert_eq!(body(&elsewhere, i)["model"], "gemini-4-neon");
        assert!(format!("{request:?}").contains("key_of_the_other"));
        assert!(!format!("{request:?}").contains("key_test"));
    }
}

#[test]
fn plan_mode_sends_only_the_ones_who_look() {
    let bench = Bench::new("agent-plan", &[]);
    bench.kit.permissions.set_mode(PermissionMode::Plan);
    let model = FakeModel::start(vec![
        Reply::calls(
            &[],
            &[errand("general", "Fix it"), errand("explore", "Look")],
        ),
        Reply::answer(&["Seen"]),
        Reply::answer(&["Ok"]),
    ]);
    play(&leading(&bench, &model), &bench.person).unwrap();
    let results = results(&bench.person);
    assert!(results[0].1 && results[0].0.contains("plan mode"));
    assert_eq!(results[1], ("Seen".into(), false));
}

#[test]
fn an_agent_from_a_file_works_as_the_file_says() {
    let home = TestFolder::new("agent-own-home");
    let agent = |file: &str, text: &str| home.write(&format!(".claude/agents/{file}"), text);
    agent(
        "reviewer.md",
        "---\ndescription: Reviews\ntools: Read, Grep\nmodel: opus\n---\nBe strict.",
    );
    agent(
        "web.md",
        "---\ndescription: Surfs\ntools: DrawPicture\n---\n",
    );
    let own = OwnAgents::find(None, Some(home.path()));
    let bench = Bench::new("agent-own", &[]);
    let (name, mut input) = errand("Reviewer", "Look at the sum");
    input["model"] = json!("groq");
    let asked = (name, input);
    let model = FakeModel::start(vec![
        Reply::calls(
            &[],
            &[asked, errand("web", "Search"), errand("boss", "Command")],
        ),
        Reply::answer(&["It is wrong"]),
        Reply::answer(&["Ok"]),
    ]);
    play(&leading_with(&bench, &model, own), &bench.person).unwrap();
    let results = results(&bench.person);
    assert_eq!(results[0], ("It is wrong".into(), false));
    assert!(results[1].1 && results[1].0.contains("can't work here"));
    let known = "There is no agent boss. There are: explore, general, reviewer.";
    assert_eq!(results[2], (known.into(), true));

    let offered = tools_in(&model, 0);
    let sends = offered.iter().position(|name| name == "spawn_agent");
    let sends = &body(&model, 0)["tools"][sends.unwrap()]["function"];
    let kinds = &sends["parameters"]["properties"]["kind"]["enum"];
    assert_eq!(*kinds, json!(["explore", "general", "reviewer"]));
    assert_eq!(tools_in(&model, 1), ["search", "read_file", "tell_agent"]);
    let brief = body(&model, 1)["messages"][0]["content"].clone();
    assert!(brief.as_str().unwrap().ends_with("Be strict."));
    let hired = bench.person.crew.hired.lock().unwrap();
    assert_eq!(hired[0].errand.kind, SubagentKind::Own("reviewer".into()));
    assert_eq!(hired[0].errand.model.as_deref(), Some("opus"));
    assert_eq!(hired[0].errand.asked_model.as_deref(), Some("groq"));
}

#[test]
fn a_stopped_agent_does_not_stop_the_others() {
    let bench = Bench::new("agent-stopped", &[]);
    let crew = &bench.person.crew;
    crew.stopped.lock().unwrap().push("Look here".into());
    let model = FakeModel::start(vec![
        Reply::calls(
            &[],
            &[
                errand("explore", "Look here"),
                errand("explore", "Look there"),
            ],
        ),
        Reply::answer(&["Seen"]),
        Reply::answer(&["Ok"]),
    ]);
    play(&leading(&bench, &model), &bench.person).unwrap();
    let results = results(&bench.person);
    assert!(results[0].1 && results[0].0.contains("The user stopped this agent"));
    assert_eq!(results[1], ("Seen".into(), false));
    assert_eq!(model.requests().len(), 3);
}

#[test]
fn an_agent_that_fails_leaves_the_work_to_the_main_one() {
    let bench = Bench::new("agent-fails", &[]);
    let refused = r#"{"error":{"message":"Not today"}}"#;
    let model = FakeModel::start(vec![
        Reply::calls(&[], &[errand("explore", "Look")]),
        Reply::answer(&["It looks"]),
        Reply::answer(&["Then I look myself"]),
    ]);
    model.reply_to(&asked_to("Look"), Reply::status(400, refused));
    let outcome = play(&leading(&bench, &model), &bench.person).unwrap();
    assert_eq!(outcome.said, "Then I look myself");
    let report = &reports(&bench.person)[0];
    assert!(report.contains("couldn't do it") && report.contains("Not today"));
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
