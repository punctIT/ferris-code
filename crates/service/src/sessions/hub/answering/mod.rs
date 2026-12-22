mod asks;
mod blocks;
mod ending;
mod preparation;
mod progress;
mod work;

use agent::provider::ChatMessage;
use agent::turn::Task;
use common::{Activity, Block, HowToAnswer, MessageId, Role, ServerEvent, SessionId};

use crate::providers::Chosen;
use crate::server::ClientId;
use crate::sessions::archive::Record;
use crate::sessions::hub::Hub;
use crate::sessions::hub::answering::preparation::Preparation;
use crate::sessions::hub::answering::work::{Desk, work};
use crate::sessions::hub::publishing::To;
use crate::sessions::session::{Run, Session};
use crate::sessions::wording;

pub use ending::Ending;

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
        if text.is_empty() || !self.load(app, id) || self.is_running(id) {
            return;
        }
        let history = vec![ChatMessage::user(text)];
        let blocks = vec![Block::Text(text.to_owned())];
        if let Some(message) = self.add_message(id, Role::User, blocks, history) {
            self.save_message(id, message);
        }
        self.bring_forward(id);
        self.begin(id, how, Begun::default(), Job::Answer);
    }

    pub(super) fn retry(&mut self, app: ClientId, id: SessionId, how: &HowToAnswer) {
        if !self.load(app, id) || self.is_running(id) {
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
        if !self.load(app, id) || self.is_running(id) {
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

    fn is_running(&self, id: SessionId) -> bool {
        self.session(id).is_some_and(|s| s.run.is_some())
    }

    fn begin(&mut self, id: SessionId, how: &HowToAnswer, begun: Begun, job: Job) {
        let Some(chosen) = self.providers.choose(&how.model, how.thinking) else {
            self.explain_no_model(id, begun.message);
            return;
        };
        let Some(session) = self.session(id) else {
            return;
        };
        let permissions = &session.kit.permissions;
        permissions.set_mode(how.mode);
        if let Some(workspace) = &session.summary.workspace {
            permissions.set_commands(self.allowed.in_folder(&workspace.folder));
        }
        let preparation = Preparation {
            summary: session.summary.clone(),
            kit: session.kit.clone(),
            question: session.last_question(),
            budget: chosen.budget,
            home: self.home.clone(),
            typed: session.typed().filter(|_| job == Job::Answer),
            talk: session.history(),
        };
        let run = self.start_work(id, chosen, preparation, begun, job);
        if let Some(session) = self.session_mut(id) {
            session.run = Some(run);
        }
        self.set_activity(id, Activity::Thinking);
    }

    fn start_work(
        &mut self,
        id: SessionId,
        chosen: Chosen,
        preparation: Preparation,
        begun: Begun,
        job: Job,
    ) -> Run {
        self.runs += 1;
        let task = Task {
            endpoint: chosen.endpoint,
            model: chosen.model.clone(),
            history: Vec::new(),
            budget: chosen.budget,
            longest_answer: chosen.longest_answer,
            thinking: chosen.thinking,
            tools: None,
        };
        let desk = Desk {
            session: id,
            run: self.runs,
            job,
            tell: self.tell.clone(),
        };
        let work = work(self.client.clone(), self.pace, task, preparation, desk);
        Run {
            number: self.runs,
            job,
            provider: chosen.kind,
            model: chosen.model,
            most_tokens: chosen.budget.most,
            message: begun.message,
            history: begun.history,
            unsaid: String::new(),
            settled: begun.settled,
            tool: None,
            asks: Vec::new(),
            task: self.runtime.spawn(work).abort_handle(),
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

    pub(super) fn skill_started(&mut self, id: SessionId, question: ChatMessage) {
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
