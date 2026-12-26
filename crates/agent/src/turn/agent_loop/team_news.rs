use crate::provider::ChatMessage;
use crate::tools::Toolbox;
use crate::turn::agent_loop::Lead;
use crate::turn::agent_loop::repetition_guard::Guard;
use crate::turn::agent_loop::user_messages::{aloud, is_answered};
use crate::turn::{Host, Progress};

const FOR_THE_TEAM: &str =
    "Do what your team asks if it is part of your task, then report only what is new.";

impl<H: Host> Lead<'_, H> {
    pub(super) fn read_reports(&mut self) -> bool {
        let reports = self.team.reports();
        let any = reports.is_some();
        if let Some(reports) = reports {
            self.note(reports);
        }
        self.read_letters() || any
    }

    fn read_letters(&mut self) -> bool {
        let Some(mail) = self.task.tools.as_ref().map(Toolbox::mail) else {
            return false;
        };
        let letters = mail.open();
        if letters.is_empty() {
            return false;
        }
        let mut whole = aloud(&letters, mail.owes());
        if is_answered(&self.window) && !self.leads() {
            whole += &format!("\n\n[{FOR_THE_TEAM}]");
        }
        for letter in letters {
            self.host.report(Progress::Read(letter));
        }
        self.note(ChatMessage::report(whole));
        self.guard = Guard::default();
        true
    }

    pub(super) fn answer_letters(&self, has_no_answer: bool) {
        let Some(mail) = self.task.tools.as_ref().map(Toolbox::mail) else {
            return;
        };
        if has_no_answer {
            mail.answers_nobody();
        } else {
            for letter in mail.answer(&self.outcome.said) {
                self.host.report(Progress::Wrote(letter));
            }
        }
    }

    pub(super) fn leads(&self) -> bool {
        let tools = self.task.tools.as_ref();
        tools.is_none_or(Toolbox::talks_to_the_user)
    }

    pub(super) fn meet(&mut self) {
        let tools = self.task.tools.as_ref();
        if let Some(team) = tools.and_then(|tools| tools.mail().meets()) {
            self.note(ChatMessage::report(team));
        }
    }

    pub(super) async fn wait_for_news(&mut self) -> bool {
        while self.team.is_out() || self.team.settles() {
            self.team.wait().await;
            if self.hear().await {
                return true;
            }
        }
        false
    }
}
