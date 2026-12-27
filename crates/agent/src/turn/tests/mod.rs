mod conversation;
mod extensions;
mod project;
pub(crate) mod subagents;
mod web;

use std::collections::VecDeque;
use std::future::pending;
use std::sync::{Arc, Mutex};

use common::{Concern, LimitOf, Sight, TaskState, ToolKind, ToolOutput, ToolStatus};
use serde_json::{Value, json};
use subagents::running::{Assistant, Crew};
use tokio::runtime::{Builder, Runtime};
use tokio::time::sleep;

use super::*;
use crate::context::Budget;
use crate::fake::{FakeModel, Reply, TestFolder};
use crate::project::workspace::Boundary;
use crate::prompts::skills::Skills;
use crate::provider::{Api, Endpoint, Key};
use crate::tools::{Kit, Toolbox};

const FAST: Pace = Pace(Duration::from_millis(4));

#[derive(Clone, Default)]
struct Person {
    seen: Arc<Mutex<Vec<Progress>>>,
    asked: Arc<Mutex<Vec<AskAbout>>>,
    replies: Arc<Mutex<VecDeque<AskReply>>>,
    says: Arc<Mutex<VecDeque<(usize, Words)>>>,
    insists: Arc<Mutex<bool>>,
    shows: Arc<Mutex<VecDeque<Result<PageSeen, String>>>>,
    wishes: Arc<Mutex<Vec<PageWish>>>,
    wants: Arc<Mutex<VecDeque<String>>>,
    crew: Arc<Crew>,
}

impl Host for Person {
    type Helper = Assistant;

    fn report(&self, progress: Progress) {
        self.seen.lock().unwrap().push(progress);
    }

    async fn ask(&self, about: AskAbout) -> AskReply {
        self.asked.lock().unwrap().push(about);
        let reply = self.replies.lock().unwrap().pop_front();
        reply.expect("nobody expected a question")
    }

    async fn helper(&self, errand: &Errand) -> Result<Assistant, String> {
        Assistant::hire(errand, self)
    }

    async fn call_back(&self, title: &str) -> Result<Former<Assistant>, String> {
        Assistant::called_back(title, self)
    }

    async fn wanted(&self) -> String {
        let wanted = self.wants.lock().unwrap().pop_front();
        match wanted {
            Some(title) => title,
            None => pending().await,
        }
    }

    async fn words(&self) -> Option<Words> {
        let steps = self.steps();
        let mut says = self.says.lock().unwrap();
        let ready = says.front().is_some_and(|(after, _)| *after <= steps);
        ready
            .then(|| says.pop_front())
            .flatten()
            .map(|(_, words)| words)
    }

    async fn called(&self, attention: Attention) {
        while !self.is_called(attention) {
            sleep(Duration::from_millis(2)).await;
        }
    }

    async fn page(&self, wish: PageWish) -> Result<PageSeen, String> {
        self.wishes.lock().unwrap().push(wish);
        let shown = self.shows.lock().unwrap().pop_front();
        shown.unwrap_or_else(|| Err("No page is open in the panel.".into()))
    }
}

impl Person {
    fn is_called(&self, attention: Attention) -> bool {
        let says = self.says.lock().unwrap();
        let first = says.front().filter(|(after, _)| *after <= self.steps());
        first.is_some() && (attention == Attention::Free || *self.insists.lock().unwrap())
    }

    fn steps(&self) -> usize {
        let seen = self.seen().into_iter();
        seen.filter(|p| matches!(p, Progress::Used(_))).count()
    }

    fn who_says(replies: &[AskReply]) -> Self {
        Self {
            replies: Arc::new(Mutex::new(replies.iter().cloned().collect())),
            ..Self::default()
        }
    }

    fn seen(&self) -> Vec<Progress> {
        self.seen.lock().unwrap().clone()
    }

    fn seen_apart_from_filling(&self) -> Vec<Progress> {
        let is_filling = |p: &Progress| matches!(p, Progress::Filled(_));
        let mut seen = self.seen();
        seen.retain(|progress| !is_filling(progress));
        seen
    }

    fn heard(&self) -> String {
        let mut text = String::new();
        for progress in self.seen() {
            match progress {
                Progress::Text(more) => text += &more,
                Progress::StartedOver => text.clear(),
                _ => {}
            }
        }
        text
    }

    fn thoughts(&self) -> String {
        let seen = self.seen().into_iter();
        let thoughts = seen.filter_map(|progress| match progress {
            Progress::Thought(more) => Some(more),
            _ => None,
        });
        thoughts.collect()
    }

    fn tools(&self) -> Vec<(ToolKind, String, ToolStatus)> {
        let seen = self.seen().into_iter();
        let done = seen.filter_map(|progress| match progress {
            Progress::ToolChanged(call) if call.status != ToolStatus::Running => {
                Some((call.kind, call.target, call.status))
            }
            _ => None,
        });
        done.collect()
    }
}

fn runtime() -> Runtime {
    Builder::new_current_thread().enable_all().build().unwrap()
}

fn task(api: Api, model: &FakeModel, history: Vec<ChatMessage>) -> Task {
    Task {
        model: Model {
            endpoint: Endpoint {
                api,
                base_url: match api {
                    Api::Claude => model.address(),
                    _ => model.url(),
                },
                key: Some(Key::new("key_test")),
                own_network: false,
            },
            name: "claude-opus-5-6".into(),
            budget: Budget::of(8000),
            longest_answer: None,
            thought: None,
            sight: Sight::Unknown,
        },
        history,
        tools: None,
        painter: None,
        album: Arc::default(),
        is_aside: false,
    }
}

fn play(task: &Task, person: &Person) -> Result<Outcome, Failure> {
    let provider = Provider::new().unwrap();
    runtime().block_on(run(&provider, task, FAST, person))
}

fn ask(replies: Vec<Reply>) -> (Result<Outcome, Failure>, Person, FakeModel) {
    let model = FakeModel::start(replies);
    let person = Person::default();
    let task = task(Api::ChatCompletions, &model, vec![ChatMessage::user("Hi")]);
    (play(&task, &person), person, model)
}

fn body(model: &FakeModel, request: usize) -> Value {
    serde_json::from_str(&model.requests()[request].body).unwrap()
}

fn project(name: &str) -> TestFolder {
    let folder = TestFolder::new(name);
    folder.write(
        "app/src/settings.rs",
        "const FILE: &str = \"settings.toml\";\n",
    );
    folder.write("app/.env", "TOKEN=hunter2\n");
    folder.write("other/notes.txt", "outside\n");
    folder
}

fn with_tools(mut task: Task, folder: &TestFolder) -> Task {
    let boundary = Boundary::new(&folder.path().join("app")).unwrap();
    task.tools = Some(Toolbox::new(boundary, Arc::default(), Kit::default(), 1));
    task
}

fn work(
    folder: &TestFolder,
    replies: Vec<Reply>,
    person: &Person,
) -> (Result<Outcome, Failure>, FakeModel) {
    let model = FakeModel::start(replies);
    let task = task(
        Api::ChatCompletions,
        &model,
        vec![ChatMessage::user("Look")],
    );
    (play(&with_tools(task, folder), person), model)
}

fn read(path: &str) -> (&'static str, Value) {
    ("read_file", json!({ "path": path }))
}

#[test]
fn an_answer_arrives_in_pieces() {
    let reply = Reply::answer(&["Hello", ", ", "world"]).header("x-ratelimit-limit-tokens: 8000");
    let (result, person, model) = ask(vec![reply]);
    let outcome = result.unwrap();
    assert!(outcome.halt.is_none());
    assert_eq!(person.heard(), "Hello, world");
    assert!(matches!(person.seen()[0], Progress::Filled(_)));
    let seen = person.seen_apart_from_filling();
    assert_eq!(seen[0], Progress::Thinking);
    let limits = vec![Limit {
        of: LimitOf::TokensPerMinute,
        most: 8000,
        left: 8000,
        full_in: 60,
    }];
    assert_eq!(seen[1], Progress::Limits(limits));
    let said = Progress::Said(ChatMessage::assistant("Hello, world"));
    assert_eq!(seen.last(), Some(&said));
    let request = &model.requests()[0];
    assert_eq!(request.header("authorization"), Some("Bearer key_test"));
    let body = body(&model, 0);
    assert_eq!(
        body["messages"][0],
        json!({ "role": "user", "content": "Hi" })
    );
    assert_eq!(body["stream"], true);
    assert_eq!(body["tools"], Value::Null);
}

#[test]
fn a_broken_answer_starts_over() {
    let (result, person, model) = ask(vec![
        Reply::broken(&["Half an"]),
        Reply::status(503, ""),
        Reply::answer(&["All of it"]),
    ]);
    assert!(result.is_ok());
    assert_eq!(person.heard(), "All of it");
    assert!(person.seen().contains(&Progress::StartedOver));
    assert_eq!(model.requests().len(), 3);
}

#[test]
fn it_gives_up_after_a_few_broken_answers() {
    let (result, person, model) = ask(vec![
        Reply::broken(&["one"]),
        Reply::broken(&["two"]),
        Reply::broken(&["three"]),
        Reply::answer(&["never asked for"]),
    ]);
    assert_eq!(result, Err(Failure::Cut));
    assert_eq!(person.heard(), "three");
    assert_eq!(model.requests().len(), 3);
}

#[test]
fn it_waits_when_the_minute_is_used_up() {
    let (result, person, _model) = ask(vec![
        Reply::status(429, "{}").header("x-ratelimit-reset-tokens: 20ms"),
        Reply::answer(&["Later"]),
    ]);
    assert!(result.is_ok());
    let first = person.seen_apart_from_filling().remove(0);
    assert!(matches!(first, Progress::LimitReached(wait) if (15..=21).contains(&wait.as_millis())));
    assert_eq!(person.heard(), "Later");
}

#[test]
fn it_does_not_wait_for_tomorrow() {
    let reply = Reply::status(429, "{}").header("retry-after: 7200");
    let (result, person, _model) = ask(vec![reply]);
    let wait = Some(Duration::from_secs(7200));
    assert_eq!(result, Err(Failure::LimitReached { wait }));
    assert!(person.seen_apart_from_filling().is_empty());
}

#[test]
fn a_rejected_key_is_not_tried_again() {
    let (result, _, model) = ask(vec![Reply::status(401, "{}")]);
    assert_eq!(result, Err(Failure::KeyRejected));
    assert_eq!(model.requests().len(), 1);
}

#[test]
fn less_is_sent_when_it_was_too_much() {
    let long = "x".repeat(6000);
    let history = vec![
        ChatMessage::user(&long),
        ChatMessage::assistant(&long),
        ChatMessage::user("And now?"),
    ];
    let model = FakeModel::start(vec![Reply::status(413, "{}"), Reply::answer(&["Fits"])]);
    assert!(
        play(
            &task(Api::ChatCompletions, &model, history),
            &Person::default()
        )
        .is_ok()
    );
    let sizes: Vec<usize> = model.requests().iter().map(|r| r.body.len()).collect();
    assert!(sizes[0] > 12_000 && sizes[1] < 1000);

    let model = FakeModel::start(vec![Reply::status(413, "{}")]);
    let task = task(Api::ChatCompletions, &model, vec![ChatMessage::user(&long)]);
    let result = play(&task, &Person::default());
    assert_eq!(result, Err(Failure::TooLarge { most: None }));
    assert_eq!(model.requests().len(), 1);
}

#[test]
fn the_window_a_model_tells_is_used_and_remembered() {
    let says = r#"{"error":{"message":"This model's maximum context length is 3000 tokens."}}"#;
    let long = "x".repeat(6000);
    let history = vec![
        ChatMessage::user(&long),
        ChatMessage::assistant(&long),
        ChatMessage::user("And now?"),
    ];
    let model = FakeModel::start(vec![Reply::status(400, says), Reply::answer(&["Fits"])]);
    let person = Person::default();
    let task = task(Api::ChatCompletions, &model, history);
    assert!(play(&task, &person).is_ok());
    assert_eq!(model.requests().len(), 2);
    let seen = person.seen();
    assert!(seen.contains(&Progress::WindowIs(3000)));
    let filled = |p: &Progress| matches!(p, Progress::Filled(share) if *share > 0.0);
    assert!(seen.iter().any(filled));
}

#[test]
fn it_keeps_trying_while_nobody_answers() {
    let model = FakeModel::start(Vec::new());
    model.close();
    let person = Person::default();
    let task = task(Api::ChatCompletions, &model, vec![ChatMessage::user("Hi")]);
    let provider = Provider::new().unwrap();
    runtime().block_on(async {
        let run = run(&provider, &task, FAST, &person);
        tokio::pin!(run);
        let end = tokio::time::Instant::now() + Duration::from_secs(9);
        while person.seen_apart_from_filling().len() < 2 && tokio::time::Instant::now() < end {
            tokio::select! {
                _ = &mut run => panic!("it gave up"),
                () = tokio::time::sleep(Duration::from_millis(5)) => {}
            }
        }
    });
    let seen = person.seen_apart_from_filling();
    assert_eq!(seen[..2], [Progress::Offline, Progress::Offline]);
}

#[test]
fn it_looks_back_once_before_it_ends() {
    let folder = project("turn-looks-back");
    let write = |path: &str| ("write_file", json!({ "path": path, "content": "1" }));
    let person = Person::who_says(&[AskReply::AllowInSession]);
    let (result, model) = work(
        &folder,
        vec![
            Reply::calls(&[], &[write("a.js"), write("b.js")]),
            Reply::answer(&["Both are written."]),
            Reply::calls(&[], &[read("a.js")]),
            Reply::answer(&["They work."]),
        ],
        &person,
    );
    assert_eq!(result.unwrap().said, "They work.");
    let sent = body(&model, 2)["messages"].as_array().unwrap().clone();
    let last = sent.last().unwrap()["content"].as_str().unwrap();
    assert!(last.starts_with("[The app looked back") && last.contains("a.js, b.js"));
    assert_eq!(model.requests().len(), 4);
}

#[test]
fn it_finds_the_answer_by_itself() {
    let folder = project("turn-finds");
    let steps = json!({ "tasks": [{ "label": "Look", "state": "active" }] });
    let person = Person::default();
    let (result, model) = work(
        &folder,
        vec![
            Reply::calls(
                &["Let me look."],
                &[
                    ("update_tasks", steps),
                    ("search", json!({ "pattern": "settings" })),
                ],
            ),
            Reply::calls(&[], &[read("src/settings.rs")]),
            Reply::answer(&["In settings.toml."]),
        ],
        &person,
    );
    assert_eq!(result.unwrap().halt, None);
    let expected = [
        (ToolKind::Search, "settings".to_owned(), ToolStatus::Passed),
        (
            ToolKind::Read,
            "src/settings.rs".to_owned(),
            ToolStatus::Passed,
        ),
    ];
    assert_eq!(person.tools(), expected);
    assert!(person.seen().iter().any(|progress| matches!(
        progress,
        Progress::Tasks(tasks) if tasks[0].state == TaskState::Active
    )));
    assert!(person.asked.lock().unwrap().is_empty());

    let last = body(&model, 2);
    let sent = last["messages"].as_array().unwrap();
    assert_eq!(sent[1]["tool_calls"].as_array().unwrap().len(), 2);
    assert!(
        sent[3]["content"]
            .as_str()
            .unwrap()
            .contains("src/settings.rs\n1:")
    );
    assert_eq!(sent[5]["tool_call_id"], "read_file-0");
    assert!(
        sent[5]["content"]
            .as_str()
            .unwrap()
            .contains("settings.toml")
    );
    assert_eq!(last["tools"].as_array().unwrap().len(), 13);
}

#[test]
fn it_asks_before_it_looks_outside() {
    let folder = project("turn-outside");
    let person = Person::who_says(&[
        AskReply::Deny {
            why: Some("not yours".into()),
        },
        AskReply::AllowInSession,
        AskReply::AllowOnce,
    ]);
    let outside = "../other/notes.txt";
    let (result, model) = work(
        &folder,
        vec![
            Reply::calls(&[], &[read(outside)]),
            Reply::calls(&[], &[read(outside), read(outside)]),
            Reply::calls(&[], &[read(".env")]),
            Reply::answer(&["Done"]),
        ],
        &person,
    );
    assert!(result.is_ok());
    let concerns: Vec<Concern> = person
        .asked
        .lock()
        .unwrap()
        .iter()
        .map(|about| match about {
            AskAbout::Permission(permission) => permission.concern,
            other => panic!("not a permission: {other:?}"),
        })
        .collect();
    let outside = Concern::OutsideFolder;
    assert_eq!(concerns, [outside, outside, Concern::MayHoldSecrets]);
    let last = body(&model, 3)["messages"].as_array().unwrap().clone();
    let content = |i: usize| last[i]["content"].as_str().unwrap().to_owned();
    assert!(content(2).contains("said: not yours") && !content(2).contains("outside"));
    assert!(content(4).contains("outside") && content(5).contains("outside"));
    assert!(content(7).contains("hunter2"));
}

#[test]
fn a_question_goes_to_the_user() {
    let folder = project("turn-question");
    let person = Person::who_says(&[AskReply::Answer("Blue".into())]);
    let question = json!({ "question": "Which one?", "options": ["Red", "Blue", "Red"] });
    let (_, model) = work(
        &folder,
        vec![
            Reply::calls(&[], &[("ask_user", question)]),
            Reply::answer(&["Blue it is"]),
        ],
        &person,
    );
    let asked = AskAbout::Question(common::Question {
        text: "Which one?".into(),
        options: vec!["Red".into(), "Blue".into()],
    });
    assert_eq!(person.asked.lock().unwrap()[..], [asked]);
    let last = body(&model, 1);
    assert_eq!(last["messages"][2]["content"], "The user answered: Blue");
}

#[test]
fn it_stops_when_it_goes_in_circles() {
    let folder = project("turn-circles");
    let same = || Reply::calls(&[], &[read("src/settings.rs")]);
    let person = Person::default();
    let (result, model) = work(&folder, vec![same(), same(), same(), same()], &person);
    assert_eq!(result.unwrap().halt, Some(Halt::Repeating));
    assert_eq!(model.requests().len(), 3);

    let wrong = |i: usize| Reply::calls(&[], &[("fly", json!({ "to": i }))]);
    let (result, model) = work(&folder, (0..9).map(wrong).collect(), &Person::default());
    assert_eq!(result.unwrap().halt, Some(Halt::Confused));
    assert_eq!(model.requests().len(), 4);
}

#[test]
fn silence_is_asked_about_once_more() {
    let folder = project("turn-silence");
    let silent = || Reply::answer(&[]);
    let replies = vec![silent(), Reply::answer(&["Here"]), silent()];
    let (result, model) = work(&folder, replies, &Person::default());
    let outcome = result.unwrap();
    assert_eq!((outcome.said.as_str(), outcome.halt), ("Here", None));
    assert_eq!(model.requests().len(), 2);

    let (result, model) = work(&folder, vec![silent(), silent()], &Person::default());
    assert_eq!(result.unwrap().halt, Some(Halt::SaidNothing));
    assert_eq!(model.requests().len(), 2);
}

#[test]
fn a_call_the_provider_could_not_read_is_asked_for_again() {
    let bad = r#"{"error":{"message":"Failed to call a function","code":"tool_use_failed"}}"#;
    let (result, person, _) = ask(vec![Reply::status(400, bad), Reply::answer(&["Better"])]);
    assert!(result.is_ok());
    assert_eq!(person.heard(), "Better");
}

#[test]
fn a_skill_is_opened_when_the_model_asks_for_it() {
    let folder = project("turn-skill");
    folder.write(
        "app/.claude/skills/release/SKILL.md",
        "---\ndescription: Ships a version\n---\nTag version $0.",
    );
    let use_skill = |name: &str| {
        let input = json!({ "name": name, "arguments": "1.2" });
        Reply::calls(&[], &[("use_skill", input)])
    };
    let replies = vec![
        use_skill("release"),
        use_skill("gone"),
        use_skill("studio"),
        Reply::answer(&["Ok"]),
    ];
    let model = FakeModel::start(replies);
    let boundary = Boundary::new(&folder.path().join("app")).unwrap();
    let skills = Arc::new(Skills::find(Some(&boundary), None));
    let mut task = task(
        Api::ChatCompletions,
        &model,
        vec![ChatMessage::user("Ship it")],
    );
    task.tools = Some(Toolbox::new(boundary, skills, Kit::default(), 1));
    let person = Person::default();
    assert_eq!(play(&task, &person).unwrap().halt, None);
    assert!(body(&model, 0)["tools"].to_string().contains("use_skill"));
    let said = body(&model, 3)["messages"].to_string();
    assert!(said.contains("Tag version 1.2."));
    assert!(said.contains("There is no skill named gone."));
    assert!(
        said.contains("You work in Ferris Studio now.") && said.contains("What to design: 1.2")
    );
}
