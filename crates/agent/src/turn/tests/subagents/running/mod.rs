mod reports;
mod side_by_side;
mod tools_and_models;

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

pub(in crate::turn::tests) fn slowly(model: &FakeModel, task: &str, pause: u64) {
    let words = [task, " is", " done"];
    let reply = Reply::answer(&words).slowly(Duration::from_millis(pause));
    model.reply_to(&asked_to(task), reply);
}
