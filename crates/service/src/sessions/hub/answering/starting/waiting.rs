use std::mem;

use agent::turn::Words;
use common::{HowToAnswer, Role, ServerEvent, SessionId, WaitingId, WaitingMessage};
use tokio::sync::oneshot::Sender;

use crate::sessions::hub::Hub;
use crate::sessions::hub::answering::Asked;
use crate::sessions::hub::publishing::To;
use crate::sessions::session::Waiting;

impl Hub {
    pub(in crate::sessions::hub::answering) fn wait_in_line(
        &mut self,
        id: SessionId,
        asked: Asked,
        how: &HowToAnswer,
        is_noted: bool,
    ) {
        self.waited += 1;
        let message = WaitingMessage {
            id: WaitingId(self.waited),
            text: asked.text,
            pictures: asked.pictures,
            now: false,
        };
        let how = how.clone();
        if let Some(session) = self.session_mut(id) {
            session.waiting.push(Waiting {
                message,
                how,
                is_noted,
            });
        }
        self.publish_waiting(id);
    }

    pub(in crate::sessions::hub::answering) fn first_in_line(
        &mut self,
        id: SessionId,
    ) -> Option<Waiting> {
        let first = self.session(id)?.waiting.first()?.message.id;
        self.leave_line(id, first)
    }

    pub(in crate::sessions::hub) fn leave_line(
        &mut self,
        id: SessionId,
        message: WaitingId,
    ) -> Option<Waiting> {
        let line = &mut self.session_mut(id)?.waiting;
        let place = line.iter().position(|w| w.message.id == message)?;
        let left = line.remove(place);
        self.may_let_go = true;
        self.publish_waiting(id);
        Some(left)
    }

    pub(in crate::sessions::hub) fn send_now(&mut self, id: SessionId, message: WaitingId) {
        if self.is_running(id) {
            self.read_next(id, message);
        } else if self.is_helper(id) {
            self.call_helper(id);
        } else if let Some(Waiting { message, how, .. }) = self.leave_line(id, message) {
            self.answer(id, message.into(), &how);
        }
    }

    fn read_next(&mut self, id: SessionId, message: WaitingId) {
        let Some(session) = self.session_mut(id) else {
            return;
        };
        let line = &mut session.waiting;
        if let Some(waiting) = line.iter_mut().find(|w| w.message.id == message) {
            waiting.message.now = true;
            line.sort_by_key(|waiting| !waiting.message.now);
            self.publish_waiting(id);
        }
    }

    pub(in crate::sessions::hub::answering) fn nobody_listens(&mut self, id: SessionId) {
        let Some(session) = self.session_mut(id) else {
            return;
        };
        if session.line().is_urgent {
            for waiting in &mut session.waiting {
                waiting.message.now = false;
            }
            self.publish_waiting(id);
        }
    }

    pub(in crate::sessions::hub) fn listening(&mut self, id: SessionId, heard: Sender<Words>) {
        let first = self.first_in_line(id);
        let Some(Waiting {
            message, is_noted, ..
        }) = first
        else {
            return;
        };
        self.close_part(id);
        let asked = Asked::from(message);
        let (blocks, history) = (asked.blocks(), vec![asked.message()]);
        if let Some(message) = self.add_message(id, Role::User, blocks, history) {
            self.save_message(id, message);
            if !is_noted {
                self.user_wrote_to(id, &asked.text);
            }
            let turn = message.0;
            let _ = heard.send(Words {
                turn,
                text: asked.text,
                pictures: asked.pictures,
            });
        }
    }

    fn close_part(&mut self, id: SessionId) {
        let Some(session) = self.session_mut(id) else {
            return;
        };
        let Some(run) = &mut session.run else {
            return;
        };
        run.settled = 0;
        run.tool = None;
        let Some(message) = run.message.take() else {
            return;
        };
        let said = mem::take(&mut run.history);
        if let Some((_, history)) = session.message_mut(message) {
            *history = said;
        }
        self.save_message(id, message);
    }

    fn publish_waiting(&self, id: SessionId) {
        if let Some(session) = self.session(id) {
            if let Some(run) = &session.run {
                run.line.send_replace(session.line());
            }
            let changed = ServerEvent::WaitingChanged {
                session: id,
                waiting: session.waiting(),
            };
            self.emit(To::Everyone, &changed);
        }
    }
}
