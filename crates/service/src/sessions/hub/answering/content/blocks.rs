use agent::provider::ChatMessage;
use common::{Block, Message, MessageId, Role, ServerEvent, SessionId, ToolStatus};

use crate::sessions::hub::Hub;
use crate::sessions::hub::publishing::To;

impl Hub {
    pub(in crate::sessions::hub::answering) fn add_message(
        &mut self,
        id: SessionId,
        role: Role,
        blocks: Vec<Block>,
        history: Vec<ChatMessage>,
    ) -> Option<MessageId> {
        let session = self.session_mut(id)?;
        let message = Message {
            id: session.next_message(),
            role,
            blocks,
        };
        let number = message.id;
        let talk = session.talk.get_or_insert_default();
        talk.messages.push((message.clone(), history));
        let started = ServerEvent::MessageStarted {
            session: id,
            message,
        };
        self.emit(To::Everyone, &started);
        Some(number)
    }

    pub(in crate::sessions::hub::answering) fn remove_message(
        &mut self,
        id: SessionId,
        message: MessageId,
    ) {
        if let Some(talk) = self.session_mut(id).and_then(|s| s.talk.as_mut()) {
            talk.messages.retain(|(m, _)| m.id != message);
        }
        let removed = ServerEvent::MessageRemoved {
            session: id,
            message,
        };
        self.emit(To::Everyone, &removed);
    }

    pub(in crate::sessions::hub::answering) fn add_block(
        &mut self,
        id: SessionId,
        block: Block,
    ) -> Option<usize> {
        let run = self.session(id)?.run.as_ref()?;
        if let Some(message) = run.message {
            return self.add_block_to(id, message, block);
        }
        let message = self.add_message(id, Role::Assistant, vec![block], Vec::new());
        self.session_mut(id)?.run.as_mut()?.message = message;
        Some(0)
    }

    pub(in crate::sessions::hub) fn add_block_to(
        &mut self,
        id: SessionId,
        message: MessageId,
        block: Block,
    ) -> Option<usize> {
        let (known, _) = self.session_mut(id)?.message_mut(message)?;
        known.blocks.push(block.clone());
        let place = known.blocks.len() - 1;
        let added = ServerEvent::BlockAdded {
            session: id,
            message,
            block,
        };
        self.emit(To::Everyone, &added);
        Some(place)
    }

    pub(in crate::sessions::hub::answering) fn replace_block(
        &mut self,
        id: SessionId,
        index: usize,
        block: Block,
    ) {
        let run = self.session(id).and_then(|s| s.run.as_ref());
        if let Some(message) = run.and_then(|run| run.message) {
            self.replace_block_of(id, message, index, block);
        }
    }

    pub(in crate::sessions::hub::answering) fn replace_block_of(
        &mut self,
        id: SessionId,
        message: MessageId,
        index: usize,
        block: Block,
    ) {
        let known = self.session_mut(id).and_then(|s| s.message_mut(message));
        let Some((known, _)) = known else {
            return;
        };
        let Some(slot) = known.blocks.get_mut(index).filter(|slot| **slot != block) else {
            return;
        };
        *slot = block.clone();
        let updated = ServerEvent::BlockUpdated {
            session: id,
            message,
            index,
            block,
        };
        self.emit(To::Everyone, &updated);
    }

    pub(in crate::sessions::hub::answering) fn stop_tool(
        &mut self,
        id: SessionId,
        message: MessageId,
        tool: Option<usize>,
    ) {
        let known = self.session_mut(id).and_then(|s| s.message_mut(message));
        let block = tool
            .zip(known)
            .and_then(|(index, (message, _))| Some((index, message.blocks.get_mut(index)?)));
        if let Some((index, Block::Tool(call))) = block
            && matches!(call.status, ToolStatus::Running | ToolStatus::Waiting)
        {
            call.status = ToolStatus::Denied;
            call.note = Some("Stopped".into());
            let updated = ServerEvent::BlockUpdated {
                session: id,
                message,
                index,
                block: Block::Tool(call.clone()),
            };
            self.emit(To::Everyone, &updated);
        }
    }
}
