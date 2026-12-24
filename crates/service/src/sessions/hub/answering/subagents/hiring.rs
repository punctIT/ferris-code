use std::time::Instant;

use agent::provider::ChatMessage;
use agent::subagent::Errand;
use agent::turn::Model;
use common::{Activity, Block, Choice, Role, ServerEvent, SessionId, Subagent, SubagentState};
use tokio::sync::oneshot;

use crate::sessions::hub::Hub;
use crate::sessions::hub::answering::Job;
use crate::sessions::hub::answering::subagents::engine::Engine;
use crate::sessions::hub::answering::working::{Desk, Hired};
use crate::sessions::hub::publishing::To;
use crate::sessions::session::archive::Talk;
use crate::sessions::session::{Run, RunsOn, Session};

impl Hub {
    pub(in crate::sessions::hub) fn helper_wanted(
        &mut self,
        id: SessionId,
        errand: Errand,
        ready: oneshot::Sender<Hired>,
    ) {
        let engine = match self.engine_for(id, &errand) {
            Ok(engine) => engine,
            Err(why) => {
                let _ = ready.send(Err(why));
                return;
            }
        };
        let Engine { runs_on, other } = engine;
        let shown = other.as_ref();
        let shown = shown.and_then(|m| self.providers.short_name(runs_on.provider, &m.name));
        let choice = runs_on.how.choice.clone();
        let Some(helper) = self.new_helper(id, &errand, choice) else {
            return;
        };
        let history = vec![ChatMessage::user(&errand.task)];
        let blocks = vec![Block::Text(errand.task)];
        if let Some(message) = self.add_message(helper, Role::User, blocks, history) {
            self.save_message(helper, message);
        }
        self.add_block(
            id,
            Block::Agent(Subagent {
                session: helper,
                kind: errand.kind,
                title: errand.title,
                model: shown,
                state: SubagentState::Queued,
                doing: None,
                steps: 0,
                seconds: 0,
            }),
        );
        self.settle(id);
        let desk = self.sit_down(helper, runs_on, other);
        self.set_activity(helper, Activity::Queued);
        if desk.is_none_or(|desk| ready.send(Ok(desk)).is_err()) {
            self.interrupt(helper);
        }
    }

    fn new_helper(&mut self, id: SessionId, errand: &Errand, choice: Choice) -> Option<SessionId> {
        let lead = self.session(id)?;
        let kit = lead.kit.for_a_helper();
        let mut header = lead.header();
        header.title.clone_from(&errand.title);
        header.pinned = false;
        header.parent = Some(id);
        header.aside = false;
        header.choice = Some(choice);
        let (helper, saved) = self.archive.create(&header);
        let mut session = Session::new(helper, header, Some(Talk::default()));
        session.kit = kit;
        self.sessions.push(session);
        self.emit(To::Everyone, &ServerEvent::Sessions(self.summaries()));
        if let Err(err) = saved {
            self.not_saved(helper, &err);
        }
        Some(helper)
    }

    pub(super) fn sit_down(
        &mut self,
        helper: SessionId,
        runs_on: RunsOn,
        model: Option<Model>,
    ) -> Option<Desk> {
        let number = self.runs + 1;
        let tell = self.tell.clone();
        let session = self.session_mut(helper)?;
        let (run, calls) = Run::new(number, Job::Answer, runs_on, session.line());
        let desk = Desk {
            session: helper,
            run: number,
            job: run.job,
            model,
            tell,
            stop: run.stop.clone(),
            line: run.line.subscribe(),
            seen: session.kit.seen.clone(),
            calls: calls.into(),
        };
        session.run = Some(run);
        self.runs = number;
        Some(desk)
    }

    pub(in crate::sessions::hub) fn helper_began(&mut self, id: SessionId) {
        if let Some(run) = self.session_mut(id).and_then(|s| s.run.as_mut()) {
            run.began = Some(Instant::now());
            self.set_activity(id, Activity::Thinking);
        }
    }
}
