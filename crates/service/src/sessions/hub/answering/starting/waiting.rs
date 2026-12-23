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
    ) {
        self.waited += 1;
        let message = WaitingMessage {
            id: WaitingId(self.waited),
            text: asked.text,
            pictures: asked.pictures,
        };
        let how = how.clone();
        if let Some(session) = self.session_mut(id) {
            session.waiting.push(Waiting { message, how });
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
        self.publish_waiting(id);
        Some(left)
    }

    pub(in crate::sessions::hub) fn send_now(&mut self, id: SessionId, message: WaitingId) {
        if let Some(Waiting { message, how }) = self.leave_line(id, message) {
            self.interrupt(id);
            self.answer(id, message.into(), &how);
        }
    }

    pub(in crate::sessions::hub) fn listening(&mut self, id: SessionId, heard: Sender<Words>) {
        let Some(Waiting { message, .. }) = self.first_in_line(id) else {
            return;
        };
        self.close_part(id);
        let asked = Asked::from(message);
        let (blocks, history) = (asked.blocks(), vec![asked.message()]);
        if let Some(message) = self.add_message(id, Role::User, blocks, history) {
            self.save_message(id, message);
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
            let changed = ServerEvent::WaitingChanged {
                session: id,
                waiting: session.waiting(),
            };
            self.emit(To::Everyone, &changed);
        }
    }
}
