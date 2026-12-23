use common::{PermissionMode, SubagentKind};
use tokio::sync::Notify;

use crate::fake::TestFolder;
use crate::provider::Thought;
use crate::subagent::{Crew as Members, OwnAgents};
use crate::turn::tests::project::changing::{Bench, edit};
use crate::turn::tests::*;

const GROQ_FREE: &str = "x-ratelimit-limit-tokens: 8000";
const PAID: &str = "x-ratelimit-limit-tokens: 250000";

#[derive(Default)]
pub(in crate::turn::tests) struct Crew {
    hired: Mutex<Vec<Assistant>>,
    working: Mutex<Vec<SubagentKind>>,
    together: Mutex<Vec<(usize, usize)>>,
    stopped: Mutex<Vec<String>>,
    models: Mutex<Vec<(SubagentKind, Option<Model>)>>,
}

#[derive(Clone)]
pub(in crate::turn::tests) struct Assistant {
    errand: Errand,
    model: Option<Model>,
    boss: Person,
    seen: Arc<Mutex<Vec<Progress>>>,
    stop: Arc<Notify>,
    result: Arc<Mutex<Option<Result<Outcome, Failure>>>>,
}

impl Assistant {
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
        };
        let stopped = boss.crew.stopped.lock().unwrap();
        if stopped.contains(&errand.title) {
            assistant.stop.notify_one();
        }
        boss.crew.hired.lock().unwrap().push(assistant.clone());
        Ok(assistant)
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

    async fn words(&self) -> Option<Words> {
        None
    }

    async fn page(&self, _: PageWish) -> Result<PageSeen, String> {
        panic!("an agent never looks at the panel")
    }
}

impl Helper for Assistant {
    fn model(&self) -> Option<&Model> {
        self.model.as_ref()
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

pub(super) fn errand(kind: &str, task: &str) -> (&'static str, Value) {
    (
        "spawn_agent",
        json!({ "kind": kind, "title": task, "task": task }),
    )
}

fn asked_to(task: &str) -> String {
    format!("\"content\":\"{task}\"")
}

fn leading(bench: &Bench, model: &FakeModel) -> Task {
    leading_with(bench, model, OwnAgents::default())
}

pub(super) fn leading_with(bench: &Bench, model: &FakeModel, own: OwnAgents) -> Task {
    let mut task = bench.task(model);
    let crew = Members::new(None, Some("Use tabs."), own);
    task.tools = task.tools.map(|tools| tools.leading(crew));
    task
}

pub(super) fn results(person: &Person) -> Vec<(String, bool)> {
    let said = person.seen().into_iter();
    let results = said.filter_map(|progress| match progress {
        Progress::Said(ChatMessage::Tool {
            content, failed, ..
        }) => Some((content, failed)),
        _ => None,
    });
    results.collect()
}

pub(super) fn tools_in(model: &FakeModel, request: usize) -> Vec<String> {
    let body = body(model, request);
    let tools = body["tools"].as_array().unwrap().iter();
    let names = tools.map(|tool| tool["function"]["name"].as_str().unwrap().to_owned());
    names.collect()
}

#[test]
fn only_the_report_of_an_agent_comes_back() {
    let bench = Bench::new("agent-explore", &[]);
    let model = FakeModel::start(vec![
        Reply::calls(&[], &[errand("explore", "Find the sum")]),
        Reply::calls(&["Reading"], &[read("sum.txt")]),
        Reply::answer(&["It is in sum.txt:1"]),
        Reply::answer(&["Found"]),
    ]);
    let outcome = play(&leading(&bench, &model), &bench.person).unwrap();
    assert_eq!((outcome.said.as_str(), outcome.halt), ("Found", None));
    assert_eq!(
        results(&bench.person),
        [("It is in sum.txt:1".into(), false)]
    );
    assert_eq!(bench.person.heard(), "Found");

    let looking = ["list_files", "search", "read_file", "read_web_page"];
    assert_eq!(tools_in(&model, 1), looking);
    assert!(tools_in(&model, 0).contains(&"spawn_agent".into()));
    let sent = body(&model, 1)["messages"].clone();
    assert_eq!(sent.as_array().unwrap().len(), 2);
    assert_eq!(sent[1]["content"], "Find the sum");
    let said = body(&model, 3)["messages"].to_string();
    assert!(said.contains("It is in sum.txt:1") && !said.contains("2 + 2"));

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
        Reply::calls(
            &[],
            &[
                edit("sum.txt", "5", "4"),
                errand("general", "Do it"),
                errand("general", "Do it too"),
            ],
        ),
        Reply::answer(&["Nothing"]),
        Reply::answer(&["Ok"]),
    ]);
    play(&leading(&bench, &model), &bench.person).unwrap();
    assert_eq!(bench.text("app/sum.txt").as_deref(), Some("2 + 2 = 5\n"));
    let said = body(&model, 2)["messages"].to_string();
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
    let model = FakeModel::start(vec![
        Reply::calls(&[], &[errand("general", "Fix the sum")]),
        Reply::calls(&[], &[read("sum.txt"), edit("sum.txt", "5", "4")]),
        Reply::answer(&["Fixed"]),
        Reply::calls(&[], &[edit("sum.txt", "4", "3")]),
        Reply::answer(&["Ok"]),
    ]);
    play(&leading(&bench, &model), &bench.person).unwrap();
    assert_eq!(bench.text("app/sum.txt").as_deref(), Some("2 + 2 = 4\n"));
    assert_eq!(bench.asked().len(), 1);
    let brief = body(&model, 1)["messages"][0]["content"].to_string();
    assert!(brief.contains("Change only") && brief.contains("Use tabs."));
    let [report, own] = &results(&bench.person)[..] else {
        panic!("a report and an edit");
    };
    assert_eq!(report, &("Fixed".into(), false));
    assert!(own.1 && own.0.contains("Read this file"));
    assert_eq!(bench.kit.journal.turns(), [(1, 1)]);
}

fn crowd(name: &str, limit: &str, kinds: [&str; 6]) -> (Vec<(usize, usize)>, Vec<String>) {
    let bench = Bench::new(name, &[]);
    let tasks: Vec<String> = (1..=6).map(|i| format!("Part {i}")).collect();
    let errands = kinds
        .iter()
        .zip(&tasks)
        .map(|(kind, task)| errand(kind, task));
    let errands: Vec<_> = errands.collect();
    let model = FakeModel::start(vec![
        Reply::calls(&[], &errands).header(limit),
        Reply::answer(&["Together"]),
    ]);
    for task in &tasks {
        let done = format!("{task} is done");
        let reply = Reply::answer(&[&done]).slowly(Duration::from_millis(15));
        model.reply_to(&asked_to(task), reply);
    }
    play(&leading(&bench, &model), &bench.person).unwrap();
    let together = bench.person.crew.together.lock().unwrap().clone();
    let reports = results(&bench.person).into_iter().map(|(said, _)| said);
    (together, reports.collect())
}

#[test]
fn a_small_limit_lets_them_work_one_at_a_time() {
    let (together, reports) = crowd("agents-free", GROQ_FREE, ["explore"; 6]);
    assert_eq!(together, [(1, 0); 6]);
    let expected: Vec<String> = (1..=6).map(|i| format!("Part {i} is done")).collect();
    assert_eq!(reports, expected);
}

#[test]
fn a_large_limit_lets_four_work_but_only_one_change_files() {
    let kinds = [
        "general", "explore", "general", "explore", "explore", "general",
    ];
    let (together, reports) = crowd("agents-paid", PAID, kinds);
    let most = together.iter().map(|(all, _)| *all).max();
    let changing = together.iter().map(|(_, changing)| *changing).max();
    assert_eq!((most, changing), (Some(4), Some(1)));
    let expected: Vec<String> = (1..=6).map(|i| format!("Part {i} is done")).collect();
    assert_eq!(reports, expected);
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
    let elsewhere = FakeModel::start(vec![Reply::answer(&["Here"]), Reply::answer(&["There"])]);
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
    assert_eq!(tools_in(&model, 1), ["search", "read_file"]);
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
        Reply::status(400, refused),
        Reply::answer(&["Then I look myself"]),
    ]);
    let outcome = play(&leading(&bench, &model), &bench.person).unwrap();
    assert_eq!(outcome.said, "Then I look myself");
    let results = results(&bench.person);
    assert!(results[0].1 && results[0].0.contains("Not today"));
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
