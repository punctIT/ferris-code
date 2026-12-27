pub(super) mod ending;

use std::future::pending;
use std::sync::Arc;
use std::sync::mpsc::Sender;
use std::time::Duration;

use agent::project::files::Seen;
use agent::provider::{Failure, Provider};
use agent::subagent::{Errand, Former, Helper};
use agent::turn::{self, Attention, Host, Model, Outcome, Pace, Progress, Task, Words};
use common::{AskAbout, AskReply, PageSeen, PageWish, SessionId};
use tokio::sync::mpsc::UnboundedReceiver;
use tokio::sync::{Mutex, Notify, oneshot, watch};
use tokio::task::spawn_blocking;
use tokio::time::timeout;

use crate::sessions::hub::News;
use crate::sessions::hub::answering::starting::preparation::Preparation;
use crate::sessions::hub::answering::{Ending, Job};
use crate::sessions::session::Line;
use crate::sessions::session::wording;

const LONGEST_LOOK: Duration = Duration::from_secs(2);

pub struct Desk {
    pub session: SessionId,
    pub run: u64,
    pub job: Job,
    pub model: Option<Model>,
    pub tell: Sender<News>,
    pub stop: Arc<Notify>,
    pub line: watch::Receiver<Line>,
    pub seen: Arc<Seen>,
    pub calls: Mutex<UnboundedReceiver<String>>,
}

pub type Hired = Result<Desk, String>;
pub type CalledBack = Result<Former<Desk>, String>;

impl Desk {
    fn tell(&self, news: impl FnOnce(SessionId, u64) -> News) {
        let _ = self.tell.send(news(self.session, self.run));
    }
}

impl Host for Desk {
    type Helper = Self;

    fn report(&self, progress: Progress) {
        self.tell(|session, run| News::Progress(session, run, progress));
    }

    async fn ask(&self, about: AskAbout) -> AskReply {
        let (answered, reply) = oneshot::channel();
        self.tell(|session, run| News::Asked(session, run, about, answered));
        reply.await.unwrap_or(AskReply::Deny { why: None })
    }

    async fn helper(&self, errand: &Errand) -> Hired {
        let (ready, desk) = oneshot::channel();
        let errand = errand.clone();
        self.tell(|session, run| News::HelperWanted(session, run, errand, ready));
        desk.await.unwrap_or(Err(wording::NOT_STARTED.into()))
    }

    async fn call_back(&self, title: &str) -> CalledBack {
        let (ready, former) = oneshot::channel();
        let title = title.to_owned();
        self.tell(|session, run| News::HelperCalled(session, run, title, ready));
        former.await.unwrap_or(Err(wording::NOT_STARTED.into()))
    }

    async fn wanted(&self) -> String {
        match self.calls.lock().await.recv().await {
            Some(title) => title,
            None => pending().await,
        }
    }

    async fn words(&self) -> Option<Words> {
        let (heard, words) = oneshot::channel();
        self.tell(|session, run| News::Listening(session, run, heard));
        words.await.ok()
    }

    async fn called(&self, attention: Attention) {
        let calls = |line: &Line| match attention {
            Attention::Free => line.anyone_waits,
            Attention::Busy => line.is_urgent,
        };
        let called = self.line.clone().wait_for(calls).await.is_ok();
        if !called {
            pending::<()>().await;
        }
    }

    async fn page(&self, wish: PageWish) -> Result<PageSeen, String> {
        let (looked, page) = oneshot::channel();
        self.tell(|session, run| News::PageWanted(session, run, wish, looked));
        page.await.unwrap_or_else(|_| Err(wording::NOT_SEEN.into()))
    }
}

impl Helper for Desk {
    fn model(&self) -> Option<&Model> {
        self.model.as_ref()
    }

    fn seen(&self) -> Arc<Seen> {
        self.seen.clone()
    }

    fn begins(&self) {
        self.tell(News::HelperBegan);
    }

    async fn stopped(&self) {
        self.stop.notified().await;
    }

    fn finished(&self, result: Result<Outcome, Failure>) {
        let ending = Ending::Finished(result);
        self.tell(|session, run| News::Finished(session, run, ending));
    }
}

async fn window_now(client: &Provider, model: &Model) -> Option<u32> {
    if !model.endpoint.is_at_home() {
        return None;
    }
    let models = timeout(LONGEST_LOOK, client.models(&model.endpoint)).await;
    let mut models = models.ok()?.ok()?.into_iter();
    models.find(|known| known.id == model.name)?.context_window
}

pub async fn work(
    client: Provider,
    pace: Pace,
    mut task: Task,
    mut preparation: Preparation,
    desk: Desk,
) {
    let window = window_now(&client, &task.model).await;
    let budget = window.map(|tokens| task.model.budget.in_a_window_of(tokens));
    if let Some(budget) = budget.filter(|budget| *budget != task.model.budget) {
        (task.model.budget, preparation.budget) = (budget, budget);
    }
    if let Some(tokens) = window {
        desk.tell(|session, run| News::WindowSeen(session, run, tokens));
    }
    let ready = spawn_blocking(|| preparation.ready()).await;
    let ending = match ready.ok().flatten() {
        Some(ready) => {
            if let Some(message) = ready.completed {
                desk.report(Progress::Completed(message));
            }
            task.history = ready.history;
            task.tools = ready.tools;
            Ending::Finished(match desk.job {
                Job::Answer => turn::run(&client, &task, pace, &desk).await,
                Job::Assist => turn::assist(&client, &task, pace, &desk).await,
                Job::Draw => turn::draw(&client, &task, pace, &desk).await,
                Job::Summarize => turn::compact(&client, &task, pace, &desk).await,
            })
        }
        None => Ending::NoFolder,
    };
    desk.tell(|session, run| News::Finished(session, run, ending));
}
