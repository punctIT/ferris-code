mod asking;
mod content;
mod starting;
mod subagents;
mod working;

use agent::context::beside;
use agent::provider::ChatMessage;
use agent::subagent::OtherModels;
use agent::turn::Task;
use common::{Activity, Block, HowToAnswer, MessageId, Notice, Role, ServerEvent, SessionId};

use crate::providers::Chosen;
use crate::server::ClientId;
use crate::sessions::hub::Hub;
use crate::sessions::hub::answering::starting::preparation::Preparation;
use crate::sessions::hub::answering::working::{Desk, work};
use crate::sessions::hub::publishing::To;
use crate::sessions::session::archive::Record;
use crate::sessions::session::wording;
use crate::sessions::session::{Run, RunsOn, Session};

pub use content::pictures::Asked;
pub use working::ending::Ending;
pub use working::{CalledBack, Hired};

const MODELS_IN_CATALOG: usize = 4;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Job {
    Answer,
    Assist,
    Draw,
    Summarize,
}

#[derive(Default)]
struct Begun {
    message: Option<MessageId>,
    settled: usize,
    history: Vec<ChatMessage>,
}

impl Hub {
    pub(super) fn prompt(&mut self, app: ClientId, id: SessionId, asked: Asked, how: &HowToAnswer) {
        if asked.is_empty() || !self.load(app, id) {
            return;
        }
        if self.is_helper(id) {
            self.tell_helper(id, asked, how);
            return;
        }
        self.now_answers(app, id, how);
        let others_wait = self.session(id).is_some_and(|s| !s.waiting.is_empty());
        if self.is_running(id) || others_wait {
            self.wait_in_line(id, asked, how, false);
        } else {
            self.answer(id, asked, how);
        }
        if !self.is_running(id) {
            self.answer_the_first_in_line(id);
        }
    }

    fn now_answers(&mut self, app: ClientId, id: SessionId, how: &HowToAnswer) {
        let choice = how.choice.clone();
        self.change(To::Only(app), id, |summary| summary.choice = Some(choice));
    }

    fn answer_the_first_in_line(&mut self, id: SessionId) -> bool {
        let first = self.first_in_line(id);
        let waited = first.is_some();
        if let Some(waiting) = first {
            self.answer(id, waiting.message.into(), &waiting.how);
        }
        waited
    }

    fn answer(&mut self, id: SessionId, asked: Asked, how: &HowToAnswer) {
        let (blocks, history) = (asked.blocks(), vec![asked.message()]);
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
        self.now_answers(app, id, how);
        let session = self.session_mut(id);
        let Some(session) = session.filter(|s| s.has_more_than_a_summary()) else {
            return;
        };
        let goes_on = !session.summary.aside;
        if goes_on && let Some((message, history)) = session.unfinished() {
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
        } else if self
            .providers
            .choose(&how.choice.model, &how.choice)
            .is_none_or(|chosen| chosen.draws)
        {
            "Choose a model that writes first. It makes the summary."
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
        self.learn_branch(id);
        let Some(chosen) = self.providers.choose(&how.choice.model, &how.choice) else {
            let why = if self.providers.default_model().is_empty() {
                wording::no_model()
            } else {
                wording::other_model()
            };
            self.explain(id, begun.message, why);
            return;
        };
        let folder = self.folder_of(id);
        if folder
            .as_deref()
            .is_some_and(|folder| self.distrusts(folder))
        {
            self.explain(id, begun.message, wording::not_trusted());
            return;
        }
        if folder.is_some() && !chosen.uses_tools && job != Job::Assist {
            let name = self.providers.short_name(chosen.kind, &chosen.model.name);
            let why = wording::no_tools(&name.unwrap_or(chosen.model.name));
            self.explain(id, begun.message, why);
            return;
        }
        let job = match job {
            Job::Answer if chosen.draws => Job::Draw,
            job => job,
        };
        let servers = folder
            .as_deref()
            .map(|folder| self.servers_in(Some(folder)));
        let allowed = folder.as_deref().map(|folder| self.allowed.of(folder));
        let Some(session) = self.session(id) else {
            return;
        };
        let is_aside = session.summary.aside;
        let permissions = &session.kit.permissions;
        permissions.set_mode(how.choice.mode);
        permissions.set_lock(self.lock.is_on());
        if let Some(allowed) = allowed {
            permissions.set_commands(allowed.commands, allowed.locked_commands);
            permissions.set_served(allowed.tools);
            permissions.allow_sites(allowed.sites);
        }
        let room = chosen.model.budget.catalog_bytes() / MODELS_IN_CATALOG;
        let bounds = self.bounds_for(chosen.kind, &chosen.model.name);
        let preparation = Preparation {
            summary: session.summary.clone(),
            kit: session.kit.clone(),
            question: session.last_question(),
            budget: chosen.model.budget,
            home: self.home.clone(),
            typed: session.typed().filter(|_| job == Job::Answer && !is_aside),
            talk: match session.summary.parent.and_then(|id| self.session(id)) {
                Some(lead) if is_aside => beside(lead.work_so_far(), session.history()),
                _ => session.history(),
            },
            is_aside,
            former: self.names_of_helpers(session.summary.parent.unwrap_or(id)),
            team_tasks: session.team_tasks().to_vec(),
            servers,
            engine: self.search.engine(),
            models: match folder {
                Some(_) => self.models_for_agents(room, &bounds),
                None => OtherModels::None,
            },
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
        let runs_on = RunsOn {
            provider: chosen.kind,
            model: model.name.clone(),
            most_tokens: model.budget.most,
            how: how.clone(),
        };
        let task = Task {
            model,
            history: Vec::new(),
            tools: None,
            painter: chosen.painter,
            album: preparation.kit.album.clone(),
            is_aside: preparation.is_aside,
        };
        let line = self.session(id).map(Session::line).unwrap_or_default();
        let (run, calls) = Run::new(self.runs, job, runs_on, line);
        let desk = Desk {
            session: id,
            run: self.runs,
            job,
            model: None,
            tell: self.tell.clone(),
            stop: run.stop.clone(),
            line: run.line.subscribe(),
            seen: preparation.kit.seen.clone(),
            calls: calls.into(),
        };
        let work = work(self.client.clone(), self.pace, task, preparation, desk);
        Run {
            message: begun.message,
            history: begun.history,
            settled: begun.settled,
            task: Some(self.runtime.spawn(work).abort_handle()),
            ..run
        }
    }

    pub(super) fn window_seen(&mut self, id: SessionId, tokens: u32) {
        let run = self.session(id).and_then(|s| s.run.as_ref());
        let Some(run) = run else {
            return;
        };
        let (kind, model, how) = (run.provider, run.model.clone(), run.how.clone());
        self.providers.learn_window(kind, &model, tokens);
        let chosen = self.providers.choose(&how.choice.model, &how.choice);
        let run = self.session_mut(id).and_then(|s| s.run.as_mut());
        if let (Some(chosen), Some(run)) = (chosen, run) {
            run.most_tokens = chosen.model.budget.most;
        }
    }

    fn explain(&mut self, id: SessionId, message: Option<MessageId>, why: Notice) {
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
