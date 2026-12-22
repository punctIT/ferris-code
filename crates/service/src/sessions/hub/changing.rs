use agent::provider::ChatMessage;
use common::{AskAbout, AskReply, Block, Concern, MessageId, PermissionMode, ProcessId, SessionId};

use crate::server::ClientId;
use crate::sessions::hub::Hub;
use crate::sessions::wording;

impl Hub {
    pub(super) fn set_mode(&mut self, id: SessionId, mode: PermissionMode) {
        let id = self.lead_of(id).unwrap_or(id);
        let Some(session) = self.session(id) else {
            return;
        };
        session.kit.permissions.set_mode(mode);
        if mode != PermissionMode::AutoAcceptEdits {
            return;
        }
        let only_a_change = |about: &AskAbout| match about {
            AskAbout::Permission(permission) => permission.concern == Concern::ChangesFiles,
            AskAbout::Question(_) | AskAbout::Plan => false,
        };
        let asks = self.asks_of(id).into_iter();
        let settled: Vec<_> = asks.filter(|ask| only_a_change(&ask.about)).collect();
        for ask in settled {
            self.reply(id, ask.id, AskReply::AllowOnce);
        }
    }

    pub(super) fn stop_process(&self, id: SessionId, process: ProcessId) {
        let commands = self.session(id).map(|session| &session.kit.commands);
        if let Some((_, running)) = commands.and_then(|commands| commands.find(process)) {
            running.stop();
        }
    }

    pub(super) fn undo_changes(&mut self, app: ClientId, id: SessionId, from: MessageId) {
        if self.is_helper(id) || !self.load(app, id) {
            return;
        }
        let Some(session) = self.session(id).filter(|session| session.run.is_none()) else {
            return;
        };
        let undone = session.kit.journal.undo(from.0);
        let last = session.last_answer();
        if undone.restored.is_empty() && undone.left_alone.is_empty() {
            return;
        }
        if let Some(message) = last {
            let notice = Block::Notice(wording::undone(&undone));
            self.add_block_to(id, message, notice);
            let known = self.session_mut(id).and_then(|s| s.message_mut(message));
            if let Some((_, history)) = known
                && !undone.restored.is_empty()
            {
                history.push(ChatMessage::user(wording::undone_for_model(&undone)));
            }
            self.save_message(id, message);
        }
        self.publish_details(id);
    }
}
