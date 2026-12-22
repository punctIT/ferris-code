use agent::provider::{ChatMessage, Failure};
use agent::turn::Outcome;
use common::{Activity, Block, Notice, Role, ServerEvent, SessionId};

use crate::sessions::archive::Record;
use crate::sessions::hub::Hub;
use crate::sessions::hub::answering::Job;
use crate::sessions::hub::publishing::To;
use crate::sessions::session::{Run, answer_every_call};
use crate::sessions::wording;

pub enum Ending {
    Finished(Result<Outcome, Failure>),
    NoFolder,
}

impl Hub {
    pub(in crate::sessions::hub) fn finished(&mut self, id: SessionId, ending: Ending) {
        let Some(run) = self.session_mut(id).and_then(|s| s.run.take()) else {
            return;
        };
        let (kind, most, job) = (run.provider, run.most_tokens.max(1), run.job);
        let said = |mut notice: Notice| {
            if job == Job::Summarize {
                notice.remedy = None;
            }
            notice
        };
        match ending {
            Ending::Finished(Ok(outcome)) => {
                self.close_answer(id, run, outcome.halt.map(wording::halted).map(said));
                if let Some(tokens) = outcome.context {
                    self.used(id, tokens as f32 / most as f32);
                }
                let after = match job {
                    Job::Answer => Activity::Done,
                    Job::Summarize => Activity::Idle,
                };
                self.set_activity(id, after);
            }
            Ending::Finished(Err(failure)) => {
                if failure == Failure::KeyRejected {
                    self.providers.key_rejected(kind);
                    self.publish_providers();
                }
                let why = wording::explain(&failure, self.providers.name(kind));
                self.close_answer(id, run, Some(said(why)));
                self.set_activity(id, Activity::Idle);
            }
            Ending::NoFolder => {
                self.close_answer(id, run, Some(said(wording::no_folder())));
                self.set_activity(id, Activity::Idle);
            }
        }
    }

    fn used(&mut self, id: SessionId, share: f32) {
        let share = share.min(1.0);
        if let Some(session) = self.session_mut(id) {
            session.talk.get_or_insert_default().context_used = share;
        }
        self.save(id, &Record::Context(share));
        self.publish_details(id);
    }

    pub(in crate::sessions::hub) fn interrupt(&mut self, id: SessionId) {
        if let Some(run) = self.session_mut(id).and_then(|s| s.run.take()) {
            run.task.abort();
            self.close_answer(id, run, None);
            self.set_activity(id, Activity::Idle);
        }
    }

    fn close_answer(&mut self, id: SessionId, mut run: Run, notice: Option<Notice>) {
        for (ask, _) in run.asks.drain(..) {
            let closed = ServerEvent::AskClosed {
                session: id,
                ask: ask.id,
            };
            self.emit(To::Everyone, &closed);
        }
        let said = run.unsaid.trim();
        if !said.is_empty() {
            run.history.push(ChatMessage::assistant(said));
        }
        answer_every_call(&mut run.history);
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
            (None, None) => None,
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
