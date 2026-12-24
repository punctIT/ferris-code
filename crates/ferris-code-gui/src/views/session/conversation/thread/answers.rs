use common::{Block, ChangedBy, Message, MessageId, Role, ToolKind};

use crate::state::store::OpenSession;

pub(in crate::views::session::conversation) fn ends_an_answer(messages: &[Message]) -> bool {
    let answers = |msg: &Message| {
        let summary =
            |block: &Block| matches!(block, Block::Tool(call) if call.kind == ToolKind::Summary);
        msg.role == Role::Assistant && (msg.blocks.is_empty() || !msg.blocks.iter().all(summary))
    };
    let mut same_question = messages
        .iter()
        .skip(1)
        .take_while(|msg| msg.role == Role::Assistant);
    messages.first().is_some_and(answers) && !same_question.any(answers)
}

pub(in crate::views::session::conversation) fn changed_by(
    open: &OpenSession,
    question: MessageId,
) -> Option<ChangedBy> {
    let mut changed = open.details.changed_by.iter();
    changed.find(|by| by.message == question).copied()
}

pub(in crate::views::session::conversation) fn has_words(message: &Message) -> bool {
    let words = matches!(
        message.blocks.last(),
        Some(Block::Text(_) | Block::Code { .. })
    );
    message.role == Role::Assistant && words
}

pub(in crate::views::session::conversation) fn whole_answer(
    messages: &[Message],
    part: usize,
) -> String {
    let asks = |msg: &Message| msg.role == Role::User;
    let (before, after) = messages.split_at(part);
    let start = before.iter().rposition(asks).map_or(0, |asked| asked + 1);
    let end = after
        .iter()
        .position(asks)
        .map_or(messages.len(), |next| part + next);
    let parts = messages[start..end].iter().map(Message::plain_text);
    let parts: Vec<String> = parts.filter(|part| !part.is_empty()).collect();
    parts.join("\n\n")
}

#[cfg(test)]
mod tests {
    use common::{ToolCall, ToolOutput, ToolStatus};

    use super::*;

    fn message(id: u64, role: Role, block: Block) -> Message {
        Message {
            id: MessageId(id),
            role,
            blocks: vec![block],
        }
    }

    fn text(id: u64, role: Role) -> Message {
        message(id, role, Block::Text(format!("Words {id}")))
    }

    fn summary(id: u64) -> Message {
        let summary = ToolCall {
            kind: ToolKind::Summary,
            target: "what was said before".into(),
            status: ToolStatus::Passed,
            note: None,
            output: ToolOutput::None,
        };
        message(id, Role::Assistant, Block::Tool(summary))
    }

    #[test]
    fn a_summary_is_not_the_end_of_an_answer() {
        let talk = [
            text(1, Role::User),
            text(2, Role::Assistant),
            summary(3),
            text(4, Role::User),
            text(5, Role::Assistant),
            text(6, Role::Assistant),
        ];
        let ends: Vec<bool> = (0..talk.len())
            .map(|i| ends_an_answer(&talk[i..]))
            .collect();
        assert_eq!(ends, [false, true, false, false, false, true]);
    }

    #[test]
    fn an_answer_is_copied_whole_from_any_of_its_parts() {
        let talk = [
            text(1, Role::Assistant),
            text(2, Role::User),
            text(3, Role::Assistant),
            summary(4),
            text(5, Role::Assistant),
            text(6, Role::User),
        ];
        assert_eq!(whole_answer(&talk, 0), "Words 1");
        for part in 2..5 {
            assert_eq!(whole_answer(&talk, part), "Words 3\n\nWords 5");
        }
    }
}
