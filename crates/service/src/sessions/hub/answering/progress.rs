use agent::turn::Progress;
use common::{Activity, Block, ServerEvent, SessionId, ToolOutput, ToolStatus};

use crate::sessions::hub::Hub;
use crate::sessions::hub::publishing::To;

impl Hub {
    pub(in crate::sessions::hub) fn progress(&mut self, id: SessionId, progress: Progress) {
        match progress {
            Progress::Thinking => {
                self.set_activity(id, Activity::Thinking);
                let run = self.session(id).and_then(|s| s.run.as_ref());
                let provider = run.map(|run| run.provider);
                if provider.is_some_and(|kind| self.providers.answered(kind)) {
                    self.publish_providers();
                }
            }
            Progress::Limits(limits) => self.learn_limits(id, limits),
            Progress::Used(usage) => self.spent(id, usage),
            Progress::Text(text) => self.write(id, text),
            Progress::StartedOver => self.start_over(id),
            Progress::Offline => self.set_activity(id, Activity::Offline),
            Progress::LimitReached(wait) => {
                let seconds = wait.as_millis().div_ceil(1000);
                let seconds = u32::try_from(seconds).unwrap_or(u32::MAX);
                self.set_activity(id, Activity::LimitReached { seconds });
            }
            Progress::Said(message) => {
                let run = self.session_mut(id).and_then(|s| s.run.as_mut());
                if let Some(run) = run {
                    run.unsaid.clear();
                    run.history.push(message);
                }
                self.settle(id);
            }
            Progress::Completed(question) => self.message_completed(id, question),
            Progress::Tasks(tasks) => {
                let blocks = self.session_mut(id).and_then(|s| s.answer_mut());
                let known = blocks.and_then(|message| {
                    let mut blocks = message.blocks.iter();
                    blocks.rposition(|block| matches!(block, Block::Tasks(_)))
                });
                match known {
                    Some(index) => self.replace_block(id, index, Block::Tasks(tasks)),
                    None => {
                        self.add_block(id, Block::Tasks(tasks));
                    }
                }
                self.settle(id);
            }
            Progress::ToolStarted(call) => {
                let doing = format!("{} {}", call.kind.label(), call.target);
                self.change_card(id, |agent| {
                    agent.steps += 1;
                    agent.doing = Some(doing);
                });
                let place = self.add_block(id, Block::Tool(call));
                if let Some(run) = self.session_mut(id).and_then(|s| s.run.as_mut()) {
                    run.tool = place;
                }
                self.settle(id);
                self.set_activity(id, Activity::Working);
            }
            Progress::ToolChanged(call) => {
                let changed =
                    call.status == ToolStatus::Passed && matches!(call.output, ToolOutput::Diff(_));
                let run = self.session(id).and_then(|s| s.run.as_ref());
                if let Some(index) = run.and_then(|run| run.tool) {
                    self.replace_block(id, index, Block::Tool(call));
                }
                if changed {
                    self.publish_details(id);
                    if let Some(lead) = self.lead_of(id) {
                        self.publish_details(lead);
                    }
                }
            }
        }
    }

    pub(super) fn settle(&mut self, id: SessionId) {
        let Some(session) = self.session_mut(id) else {
            return;
        };
        let blocks = session.answer_mut().map_or(0, |m| m.blocks.len());
        if let Some(run) = &mut session.run {
            run.settled = blocks;
        }
    }

    fn write(&mut self, id: SessionId, text: String) {
        let Some(run) = self.session_mut(id).and_then(|s| s.run.as_mut()) else {
            return;
        };
        run.unsaid.push_str(&text);
        let settled = run.settled;
        let known = self.session_mut(id).and_then(|s| s.answer_mut());
        let writing = known.filter(|message| message.blocks.len() > settled);
        if let Some(message) = writing
            && let Some(Block::Text(written)) = message.blocks.last_mut()
        {
            written.push_str(&text);
            let delta = ServerEvent::TextDelta {
                session: id,
                message: message.id,
                text,
            };
            self.emit(To::Everyone, &delta);
        } else {
            let text = text.trim_start();
            if text.is_empty() {
                return;
            }
            self.add_block(id, Block::Text(text.to_owned()));
        }
        self.set_activity(id, Activity::Working);
    }

    fn start_over(&mut self, id: SessionId) {
        let Some(session) = self.session_mut(id) else {
            return;
        };
        let Some(run) = &mut session.run else {
            return;
        };
        run.unsaid.clear();
        let settled = run.settled;
        if settled == 0
            && let Some(message) = run.message.take()
        {
            self.remove_message(id, message);
        } else if let Some(message) = session.answer_mut() {
            message.blocks.truncate(settled);
            let changed = ServerEvent::MessageChanged {
                session: id,
                message: message.clone(),
            };
            self.emit(To::Everyone, &changed);
        }
        self.set_activity(id, Activity::Thinking);
    }
}
