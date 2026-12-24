use std::sync::Arc;
use std::sync::mpsc::Sender;

use agent::provider::{Failure, Provider};
use agent::subagent::{Errand, Helper};
use agent::turn::{self, Host, Model, Outcome, Pace, Progress, Task, Words};
use common::{AskAbout, AskReply, PageSeen, PageWish, SessionId};
use tokio::sync::{Notify, oneshot};
use tokio::task::spawn_blocking;

use crate::sessions::hub::News;
use crate::sessions::hub::answering::starting::preparation::Preparation;
use crate::sessions::hub::answering::{Ending, Job};
use crate::sessions::wording;

pub struct Desk {
    pub session: SessionId,
    pub run: u64,
    pub job: Job,
    pub model: Option<Model>,
    pub tell: Sender<News>,
    pub stop: Arc<Notify>,
}

pub type Hired = Result<Desk, String>;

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

    async fn words(&self) -> Option<Words> {
        let (heard, words) = oneshot::channel();
        self.tell(|session, run| News::Listening(session, run, heard));
        words.await.ok()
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

pub async fn work(
    client: Provider,
    pace: Pace,
    mut task: Task,
    preparation: Preparation,
    desk: Desk,
) {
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
                Job::Draw => turn::draw(&client, &task, pace, &desk).await,
                Job::Summarize => turn::compact(&client, &task, pace, &desk).await,
            })
        }
        None => Ending::NoFolder,
    };
    desk.tell(|session, run| News::Finished(session, run, ending));
}
