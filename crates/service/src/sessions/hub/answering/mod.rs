mod asks;
mod blocks;
mod ending;
mod helpers;
mod preparation;
mod progress;
mod waiting;
mod work;

use std::sync::Arc;

use agent::provider::ChatMessage;
use agent::turn::Task;
use common::{Activity, Block, HowToAnswer, MessageId, Role, ServerEvent, SessionId};
use tokio::sync::Notify;

use crate::providers::Chosen;
use crate::server::ClientId;
use crate::sessions::archive::Record;
use crate::sessions::hub::Hub;
use crate::sessions::hub::answering::preparation::Preparation;
use crate::sessions::hub::answering::work::{Desk, work};
use crate::sessions::hub::publishing::To;
use crate::sessions::session::{Run, Session, Waiting};
use crate::sessions::wording;

pub use ending::Ending;
pub use work::Hired;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Job {
    Answer,
    Summarize,
}

#[derive(Default)]
struct Begun {
    message: Option<MessageId>,
    settled: usize,
    history: Vec<ChatMessage>,
}

impl Hub {
    pub(super) fn prompt(&mut self, app: ClientId, id: SessionId, text: &str, how: &HowToAnswer) {
        let text = text.trim();
        if text.is_empty() || self.is_helper(id) || !self.load(app, id) {
            return;
        }
        let others_wait = self.session(id).is_some_and(|s| !s.waiting.is_empty());
        if self.is_running(id) || others_wait {
            self.wait_in_line(id, text, how);
        } else {
            self.answer(id, text, how);
        }
        if !self.is_running(id) {
            self.answer_the_first_in_line(id);
        }
    }

    fn answer_the_first_in_line(&mut self, id: SessionId) -> bool {
        let first = self.first_in_line(id);
        if let Some(Waiting { message, how }) = &first {
            self.answer(id, &message.text, how);
        }
        first.is_some()
    }

    fn answer(&mut self, id: SessionId, text: &str, how: &HowToAnswer) {
        let history = vec![ChatMessage::user(text)];
        let blocks = vec![Block::Text(text.to_owned())];
        if let Some(message) = self.add_message(id, Role::User, blocks, history) {
            self.save_message(id, message);
        }
        self.bring_forward(id);
        self.begin(id, how, Begun::default(), Job::Answer);
    }

    pub(super) fn retry(&mut self, app: ClientId, id: SessionId, how: &HowToAnswer) {
        if !self.may_begin(app, id) {
            return;
        }
        let session = self.session_mut(id);
        let Some(session) = session.filter(|s| s.has_more_than_a_summary()) else {
            return;
        };
        if let Some((message, history)) = session.unfinished() {
            let begun = Begun {
                message: Some(message.id),
                settled: message.blocks.len(),
                history,
            };
            let changed = ServerEvent::MessageChanged {
                session: id,
                message,
            };
            self.emit(To::Everyone, &changed);
            self.begin(id, how, begun, Job::Answer);
            return;
        }
        if let Some(answer) = session.last_answer() {
            self.remove_message(id, answer);
            self.save(id, &Record::Removed(answer));
        }
        let asked = self.session(id).is_some_and(|s| !s.history().is_empty());
        if asked {
            self.begin(id, how, Begun::default(), Job::Answer);
        }
    }

    pub(super) fn compact(&mut self, app: ClientId, id: SessionId, how: &HowToAnswer) {
        if !self.may_begin(app, id) {
            return;
        }
        let problem = if !self
            .session(id)
            .is_some_and(Session::has_more_than_a_summary)
        {
            "There is nothing to summarize yet."
        } else if self.providers.choose(&how.model, how.thinking).is_none() {
            "Choose a model first. It writes the summary."
        } else {
            self.begin(id, how, Begun::default(), Job::Summarize);
            return;
        };
        self.complain(To::Only(app), Some(id), problem.into());
    }

    fn may_begin(&mut self, app: ClientId, id: SessionId) -> bool {
        !self.is_helper(id) && self.load(app, id) && !self.is_running(id)
    }

    fn is_running(&self, id: SessionId) -> bool {
        self.session(id).is_some_and(|s| s.run.is_some())
    }

    fn begin(&mut self, id: SessionId, how: &HowToAnswer, begun: Begun, job: Job) {
        let Some(chosen) = self.providers.choose(&how.model, how.thinking) else {
            self.explain_no_model(id, begun.message);
            return;
        };
        let folder = self.folder_of(id);
        let servers = folder
            .as_deref()
            .map(|folder| self.servers_in(Some(folder)));
        let Some(session) = self.session(id) else {
            return;
        };
        let permissions = &session.kit.permissions;
        permissions.set_mode(how.mode);
        if let Some(folder) = &folder {
            permissions.set_commands(self.commands.of(folder));
            permissions.set_served(self.tools.of(folder));
            permissions.allow_sites(self.sites.of(folder));
        }
        let preparation = Preparation {
            summary: session.summary.clone(),
            kit: session.kit.clone(),
            question: session.last_question(),
            budget: chosen.model.budget,
            home: self.home.clone(),
            typed: session.typed().filter(|_| job == Job::Answer),
            talk: session.history(),
            servers,
        };
        let run = self.start_work(id, chosen, how, preparation, begun, job);
        if let Some(session) = self.session_mut(id) {
            session.run = Some(run);
        }
        self.set_activity(id, Activity::Thinking);
    }

    fn start_work(
        &mut self,
        id: SessionId,
        chosen: Chosen,
        how: &HowToAnswer,
        preparation: Preparation,
        begun: Begun,
        job: Job,
    ) -> Run {
        self.runs += 1;
        let model = chosen.model;
        let (name, most_tokens) = (model.name.clone(), model.budget.most);
        let task = Task {
            model,
            history: Vec::new(),
            tools: None,
        };
        let stop = Arc::new(Notify::new());
        let desk = Desk {
            session: id,
            run: self.runs,
            job,
            model: None,
            tell: self.tell.clone(),
            stop: stop.clone(),
        };
        let work = work(self.client.clone(), self.pace, task, preparation, desk);
        Run {
            number: self.runs,
            job,
            provider: chosen.kind,
            model: name,
            most_tokens,
            how: how.clone(),
            message: begun.message,
            history: begun.history,
            unsaid: String::new(),
            settled: begun.settled,
            tool: None,
            asks: Vec::new(),
            task: Some(self.runtime.spawn(work).abort_handle()),
            stop,
            began: None,
        }
    }

    fn explain_no_model(&mut self, id: SessionId, message: Option<MessageId>) {
        let why = if self.providers.default_model().is_empty() {
            wording::no_model()
        } else {
            wording::other_model()
        };
        let why = Block::Notice(why);
        let message = match message {
            Some(message) => self.add_block_to(id, message, why).map(|_| message),
            None => self.add_message(id, Role::Assistant, vec![why], Vec::new()),
        };
        if let Some(message) = message {
            self.save_message(id, message);
        }
        self.set_activity(id, Activity::Idle);
    }

    pub(super) fn message_completed(&mut self, id: SessionId, question: ChatMessage) {
        let talk = self.session_mut(id).and_then(|s| s.talk.as_mut());
        let asked = talk.and_then(|talk| {
            let mut messages = talk.messages.iter_mut().rev();
            messages.find(|(message, _)| message.role == Role::User)
        });
        if let Some((message, history)) = asked {
            let message = message.id;
            *history = vec![question];
            self.save_message(id, message);
        }
    }
}
