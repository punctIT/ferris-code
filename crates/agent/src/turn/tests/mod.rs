mod conversation;
mod extensions;
mod project;
mod steps;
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
