use agent::turn::Progress;
use common::{Activity, Block, ServerEvent, SessionId, Thoughts, ToolOutput, ToolStatus};

use crate::sessions::hub::Hub;
use crate::sessions::hub::publishing::To;
use crate::storage::log;

const MOST_THOUGHTS: usize = 64 * 1024;

impl Hub {
    pub(in crate::sessions::hub) fn progress(&mut self, id: SessionId, progress: Progress) {
        let waits = matches!(progress, Progress::Waiting);
        if let Some(run) = self.session_mut(id).and_then(|s| s.run.as_mut()) {
            run.waits = waits;
        }
        match progress {
            Progress::Waiting => self.lead_is_now(id),
            Progress::Asleep => self.falls_asleep(id),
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
            Progress::Filled(share) => self.filled(id, share),
            Progress::WindowIs(tokens) => self.window_seen(id, tokens),
            Progress::NotReused(why) => log::line(&format!("session {}: {why}", id.0)),
            Progress::Thought(thought) => self.think(id, thought),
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
            Progress::Wrote(letter) => self.letter_written(id, letter),
            Progress::Shared(change) => self.team_tasks_changed(id, change),
            Progress::Read(letter) => {
                self.add_block(id, Block::Letter(letter));
                self.settle(id);
            }
            Progress::Picture(picture) => {
                self.add_block(id, Block::Picture(picture));
                self.settle(id);
            }
            Progress::ToolStarted(call) => {
                let doing = format!("{} {}", call.kind.label(), call.target);
                let _ = self.change_card(id, |agent| {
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

    fn think(&mut self, id: SessionId, thought: String) {
        let Some(session) = self.session_mut(id) else {
            return;
        };
        let settled = session.run.as_ref().map_or(0, |run| run.settled);
        let known = session.answer_mut();
        if let Some(message) = known.filter(|message| message.blocks.len() > settled)
            && let Some(Block::Thoughts(thoughts)) = message.blocks.last_mut()
            && thoughts.seconds.is_none()
        {
            if thoughts.text.len() > MOST_THOUGHTS {
                return;
            }
            thoughts.text.push_str(&thought);
            let delta = ServerEvent::TextDelta {
                session: id,
                message: message.id,
                text: thought,
            };
            self.emit(To::Everyone, &delta);
            return;
        }
        let text = thought.trim_start();
        if text.is_empty() {
            return;
        }
        if session.summary.activity != Activity::Thinking {
            self.set_activity(id, Activity::Thinking);
        }
        let thoughts = Thoughts {
            text: text.to_owned(),
            seconds: None,
        };
        self.add_block(id, Block::Thoughts(thoughts));
    }

    pub(in crate::sessions::hub::answering) fn stop_thinking(&mut self, id: SessionId) {
        let Some(session) = self.session_mut(id) else {
            return;
        };
        let seconds = session.busy_for().in_this_activity.max(1);
        let Some(blocks) = session.answer_mut().map(|message| &message.blocks) else {
            return;
        };
        let last = blocks.len().saturating_sub(1);
        if let Some(Block::Thoughts(thoughts)) = blocks.last()
            && thoughts.seconds.is_none()
        {
            let thoughts = Thoughts {
                text: thoughts.text.trim_end().to_owned(),
                seconds: Some(seconds),
            };
            self.replace_block(id, last, Block::Thoughts(thoughts));
        }
    }

    pub(in crate::sessions::hub::answering) fn settle(&mut self, id: SessionId) {
        self.stop_thinking(id);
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
            self.stop_thinking(id);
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
