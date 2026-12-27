use agent::provider::{ChatMessage, Failure};
use agent::turn::Outcome;
use common::{Activity, Block, Notice, Role, SessionId, SubagentState};

use crate::sessions::hub::Hub;
use crate::sessions::hub::answering::Job;
use crate::sessions::session::archive::Record;
use crate::sessions::session::wording;
use crate::sessions::session::{Run, answer_every_call};
use crate::storage::log;

const WORTH_SHOWING: f32 = 0.001;

pub enum Ending {
    Finished(Result<Outcome, Failure>),
    NoFolder,
}

impl Hub {
    pub(in crate::sessions::hub) fn finished(&mut self, id: SessionId, ending: Ending) {
        self.stop_thinking(id);
        let folder = self.folder_of(id);
        self.mcp.used(folder.as_deref());
        self.learn_branch(id);
        let Some(run) = self.session_mut(id).and_then(|s| s.run.take()) else {
            return;
        };
        self.may_let_go = true;
        let (kind, job) = (run.provider, run.job);
        let (began, helper) = (run.began, self.is_helper(id));
        self.put_down_tasks(id);
        let said = |mut notice: Notice| {
            if job == Job::Summarize || helper {
                notice.remedy = None;
            }
            notice
        };
        match ending {
            Ending::Finished(Ok(outcome)) => {
                let how = match outcome.halt {
                    Some(_) => SubagentState::Failed,
                    None => SubagentState::Done,
                };
                let why = if helper {
                    outcome.halt.map(wording::helper_halted)
                } else {
                    outcome.halt.map(wording::halted)
                };
                self.close_answer(id, run, why.map(said));
                self.helper_ended(id, began, how);
                if helper {
                    self.set_activity(id, Activity::Idle);
                    self.call_helper(id);
                    return;
                }
                if self.answer_the_first_in_line(id) {
                    return;
                }
                let after = if job != Job::Summarize && !self.is_aside(id) {
                    Activity::Done
                } else {
                    Activity::Idle
                };
                self.set_activity(id, after);
                self.call_waiting_helpers(id);
            }
            Ending::Finished(Err(failure)) => {
                if matches!(failure, Failure::KeyRejected | Failure::SignInNeeded) {
                    self.providers.rejected(kind, &failure);
                    self.publish_providers();
                }
                if failure == Failure::NoTools {
                    self.providers.refuses_tools(kind, &run.model);
                    self.publish_providers();
                }
                log::line(&format!(
                    "the answer in session {} failed: {failure:?}",
                    id.0
                ));
                let why = wording::explain(&failure, kind, self.providers.name(kind));
                self.close_answer(id, run, Some(said(why)));
                self.helper_ended(id, began, SubagentState::Failed);
                self.set_activity(id, Activity::Idle);
            }
            Ending::NoFolder => {
                self.close_answer(id, run, Some(said(wording::no_folder())));
                self.set_activity(id, Activity::Idle);
            }
        }
    }

    pub(in crate::sessions::hub::answering) fn filled(&mut self, id: SessionId, share: f32) {
        let Some(session) = self.session_mut(id) else {
            return;
        };
        let talk = session.talk.get_or_insert_default();
        if (talk.context_used - share).abs() > WORTH_SHOWING {
            talk.context_used = share;
            self.publish_details(id);
        }
    }

    fn remember_how_full(&mut self, id: SessionId) {
        let talk = self.session(id).and_then(|s| s.talk.as_ref());
        if let Some(share) = talk.map(|talk| talk.context_used) {
            self.save(id, &Record::Context(share));
        }
    }

    pub(in crate::sessions::hub) fn interrupt(&mut self, id: SessionId) {
        let Some(run) = self.session(id).and_then(|s| s.run.as_ref()) else {
            return;
        };
        run.stop();
        let mut helpers = self.helpers_of(id);
        helpers.retain(|helper| self.is_running(*helper));
        for helper in &helpers {
            self.interrupt(*helper);
        }
        self.stop_thinking(id);
        if let Some(run) = self.session_mut(id).and_then(|s| s.run.take()) {
            self.may_let_go = true;
            let began = run.began;
            self.close_answer(id, run, None);
            self.put_down_tasks(id);
            if !helpers.is_empty() {
                let tasks = self.session(id).map_or(&[][..], |s| s.team_tasks());
                self.remember(id, wording::agents_stopped(tasks));
            }
            self.helper_ended(id, began, SubagentState::Stopped);
            self.set_activity(id, Activity::Idle);
        }
    }

    fn remember(&mut self, id: SessionId, what: ChatMessage) {
        let talk = self.session_mut(id).and_then(|s| s.talk.as_mut());
        if let Some((message, history)) = talk.and_then(|talk| talk.messages.last_mut()) {
            let message = message.id;
            history.push(what);
            self.save_message(id, message);
        }
    }

    fn close_answer(&mut self, id: SessionId, mut run: Run, notice: Option<Notice>) {
        self.nobody_listens(id);
        self.remember_how_full(id);
        for (ask, _) in run.asks.drain(..) {
            self.ask_closed(id, &ask);
        }
        self.close_asks_from(id);
        let said = run.unsaid.trim();
        if !said.is_empty() {
            run.history.push(ChatMessage::assistant(said));
        }
        answer_every_call(&mut run.history, wording::STOPPED);
        let message = match (run.message, notice) {
            (Some(message), notice) => {
                self.stop_tool(id, message, run.tool);
                if let Some(notice) = notice {
                    self.add_block_to(id, message, Block::Notice(notice));
                }
                Some(message)
            }
            (None, Some(notice)) => {
                let blocks = vec![Block::Notice(notice)];
                self.add_message(id, Role::Assistant, blocks, Vec::new())
            }
            (None, None) => {
                for said in run.history.drain(..) {
                    self.remember(id, said);
                }
                None
            }
        };
        let Some(message) = message else {
            return;
        };
        let known = self.session_mut(id).and_then(|s| s.message_mut(message));
        if let Some((_, history)) = known {
            *history = run.history;
        }
        self.save_message(id, message);
    }
}
