use agent::provider::ChatMessage;
use common::{Block, Message, MessageId, Role};

use crate::sessions::session::{Session, wording};

pub fn answer_every_call(history: &mut Vec<ChatMessage>, how: &str) {
    let Some(last) = history.iter().rposition(|m| !m.calls().is_empty()) else {
        return;
    };
    let answered: Vec<String> = history[last..]
        .iter()
        .filter_map(|message| match message {
            ChatMessage::Tool { call, .. } => Some(call.clone()),
            _ => None,
        })
        .collect();
    let calls = history[last].calls().iter();
    let missing: Vec<ChatMessage> = calls
        .filter(|call| !answered.contains(&call.id))
        .map(|call| ChatMessage::Tool {
            call: call.id.clone(),
            content: how.into(),
            failed: true,
            pictures: Vec::new(),
        })
        .collect();
    let end = last + 1 + answered.len();
    history.splice(end..end, missing);
}

impl Session {
    pub fn history(&self) -> Vec<ChatMessage> {
        let talk = self.talk.iter().flat_map(|t| &t.messages);
        talk.flat_map(|(_, history)| history.clone()).collect()
    }

    pub fn work_so_far(&self) -> Vec<ChatMessage> {
        let going_on = self.run.as_ref().and_then(|run| run.message);
        let talk = self.talk.iter().flat_map(|t| &t.messages);
        let said = talk.filter(|(message, _)| Some(message.id) != going_on);
        let mut work: Vec<_> = said.flat_map(|(_, history)| history.clone()).collect();
        if let Some(run) = &self.run {
            let mut now = run.history.clone();
            answer_every_call(&mut now, wording::STILL_GOING);
            work.extend(now);
        }
        work
    }

    pub fn has_more_than_a_summary(&self) -> bool {
        let talk = self.talk.iter().flat_map(|t| t.messages.iter().rev());
        let newest = talk.flat_map(|(_, history)| history.iter().rev()).next();
        newest.is_some_and(|m| !matches!(m, ChatMessage::Summary { .. }))
    }

    pub fn typed(&self) -> Option<String> {
        let (message, history) = self.talk.as_ref()?.messages.last()?;
        let text = message.plain_text();
        let untouched =
            matches!(&history[..], [ChatMessage::User { content, .. }] if *content == text);
        (message.role == Role::User && untouched).then_some(text)
    }

    pub fn last_question(&self) -> Option<MessageId> {
        let messages = &self.talk.as_ref()?.messages;
        let mut asked = messages.iter().rev().filter(|(m, _)| m.role == Role::User);
        asked.next().map(|(message, _)| message.id)
    }

    pub fn next_message(&self) -> MessageId {
        let used = self.talk.iter().flat_map(|t| &t.messages);
        MessageId(used.map(|(m, _)| m.id.0).max().unwrap_or(0) + 1)
    }

    pub fn message_mut(&mut self, id: MessageId) -> Option<&mut (Message, Vec<ChatMessage>)> {
        let messages = &mut self.talk.as_mut()?.messages;
        messages.iter_mut().rev().find(|(m, _)| m.id == id)
    }

    pub fn answer_mut(&mut self) -> Option<&mut Message> {
        let message = self.run.as_ref()?.message?;
        self.message_mut(message).map(|(message, _)| message)
    }

    pub fn last_answer(&self) -> Option<MessageId> {
        let (last, _) = self.talk.as_ref()?.messages.last()?;
        (last.role == Role::Assistant).then_some(last.id)
    }

    pub fn unfinished(&mut self) -> Option<(Message, Vec<ChatMessage>)> {
        let last = self.last_answer()?;
        let (message, history) = self.message_mut(last)?;
        let is_kept = |m: &ChatMessage| {
            matches!(
                m,
                ChatMessage::Tool { .. } | ChatMessage::Summary { .. } | ChatMessage::Report { .. }
            )
        };
        let steps = history.iter().rposition(is_kept)?;
        let mut after = history.split_off(steps + 1);
        after.retain(|m| matches!(m, ChatMessage::User { .. }));
        history.append(&mut after);
        let words = |block: &Block| {
            matches!(
                block,
                Block::Text(_) | Block::Thoughts(_) | Block::Notice(_)
            )
        };
        while message.blocks.last().is_some_and(words) {
            message.blocks.pop();
        }
        Some((message.clone(), history.clone()))
    }
}
