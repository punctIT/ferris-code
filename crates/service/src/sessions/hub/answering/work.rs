use std::sync::mpsc::Sender;

use agent::provider::Provider;
use agent::turn::{self, Host, Pace, Progress, Task};
use common::{AskAbout, AskReply, SessionId};
use tokio::sync::oneshot;
use tokio::task::spawn_blocking;

use crate::sessions::hub::News;
use crate::sessions::hub::answering::preparation::Preparation;
use crate::sessions::hub::answering::{Ending, Job};

pub struct Desk {
    pub session: SessionId,
    pub run: u64,
    pub job: Job,
    pub tell: Sender<News>,
}

impl Desk {
    fn tell(&self, news: impl FnOnce(SessionId, u64) -> News) {
        let _ = self.tell.send(news(self.session, self.run));
    }
}

impl Host for Desk {
    fn report(&self, progress: Progress) {
        self.tell(|session, run| News::Progress(session, run, progress));
    }

    async fn ask(&self, about: AskAbout) -> AskReply {
        let (answered, reply) = oneshot::channel();
        self.tell(|session, run| News::Asked(session, run, about, answered));
        reply.await.unwrap_or(AskReply::Deny { why: None })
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
            if let Some(skill) = ready.skill {
                desk.tell(|session, run| News::SkillStarted(session, run, skill));
            }
            task.history = ready.history;
            task.tools = ready.tools;
            Ending::Finished(match desk.job {
                Job::Answer => turn::run(&client, &task, pace, &desk).await,
                Job::Summarize => turn::compact(&client, &task, pace, &desk).await,
            })
        }
        None => Ending::NoFolder,
    };
    desk.tell(|session, run| News::Finished(session, run, ending));
}
