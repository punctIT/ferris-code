use tokio::select;
use tokio::sync::watch;

use crate::provider::ChatMessage;
use crate::subagent::{Mailbox, Next, report};
use crate::tools::{Toolbox, most_bytes};
use crate::turn::agent_loop::Lead;
use crate::turn::agent_loop::final_review::Review;
use crate::turn::agent_loop::repetition_guard::Guard;
use crate::turn::{Attention, Halt, Host, Outcome, Progress, Task};

pub(super) fn mail_on_the_list(task: &Task) -> Option<&Mailbox> {
    let mail = task.tools.as_ref().map(Toolbox::mail);
    mail.filter(|mail| mail.is_on_the_list())
}

impl<H: Host> Lead<'_, H> {
    pub(super) async fn ends_a_task(&mut self, halt: Option<Halt>) -> bool {
        let Some(mail) = mail_on_the_list(self.task) else {
            return false;
        };
        let mut news = mail.news();
        if halt.is_some() {
            mail.answers_nobody();
        }
        while halt.is_none() && mail.holds_a_task() {
            if mail.has_letters() && self.hear().await {
                mail.sit_down().await;
                return true;
            }
            if !mail.is_owed() {
                break;
            }
            mail.stand_up();
            if self.is_called(&mut news).await && self.hear().await {
                mail.sit_down().await;
                return true;
            }
        }
        let outcome = Outcome {
            halt,
            ..self.outcome.clone()
        };
        let done = report(&Ok(outcome), self.most_bytes());
        mail.hand_in(&done.content, !done.failed);
        self.tell_changes(mail);
        self.next_task().await
    }

    pub(super) async fn next_task(&mut self) -> bool {
        let Some(mail) = mail_on_the_list(self.task) else {
            return false;
        };
        let mut news = mail.news();
        let mut waits = false;
        loop {
            if self.hear().await {
                mail.sit_down().await;
                return true;
            }
            match mail.next_task(self.most_bytes()) {
                Next::Task { letter, words } => {
                    self.tell_changes(mail);
                    mail.sit_down().await;
                    self.begin_again();
                    self.host.report(Progress::Read(letter));
                    self.note(ChatMessage::report(words));
                    return true;
                }
                Next::Later => {}
                Next::Nothing => return false,
            }
            mail.stand_up();
            if !waits {
                waits = true;
                self.host.report(Progress::Waiting);
            }
            while !self.is_called(&mut news).await {
                if !mail.waits_for_a_task() {
                    break;
                }
            }
        }
    }

    async fn is_called(&self, news: &mut watch::Receiver<()>) -> bool {
        select! {
            biased;
            () = self.host.called(Attention::Free) => true,
            _ = news.changed() => {
                let mail = self.task.tools.as_ref().map(Toolbox::mail);
                mail.is_some_and(Mailbox::has_letters)
            }
        }
    }

    fn begin_again(&mut self) {
        self.steps = 0;
        self.guard = Guard::default();
        self.review = Review::default();
        self.may_ask_again = true;
        self.outcome.said.clear();
    }

    fn most_bytes(&self) -> usize {
        most_bytes(self.task.model.budget.most)
    }

    fn tell_changes(&self, mail: &Mailbox) {
        let tell = |change| self.host.report(Progress::Shared(change));
        mail.post().tell_changes(tell);
    }
}
