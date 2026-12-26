use serde::{Deserialize, Serialize};

use crate::{Block, Message, ToolKind, ToolOutput};

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct Earlier {
    pub count: u32,
    pub cards: Vec<Message>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Wanted {
    OnePage,
    Everything,
}

impl Earlier {
    pub fn add<'a>(&mut self, messages: impl IntoIterator<Item = &'a Message>) {
        for message in messages {
            self.count = self.count.saturating_add(1);
            self.cards.extend(only_cards(message));
        }
    }
}

fn only_cards(message: &Message) -> Option<Message> {
    let last = message.blocks.iter().rposition(is_a_card)?;
    let blocks = message.blocks[..=last].iter().map(|block| {
        if is_a_card(block) {
            block.clone()
        } else {
            Block::Text(String::new())
        }
    });
    Some(Message {
        id: message.id,
        role: message.role,
        blocks: blocks.collect(),
    })
}

fn is_a_card(block: &Block) -> bool {
    match block {
        Block::Agent(_) => true,
        Block::Tool(call) => {
            call.kind == ToolKind::Plan && matches!(call.output, ToolOutput::Markdown(_))
        }
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        MessageId, Role, SessionId, Subagent, SubagentKind, SubagentState, ToolCall, ToolStatus,
    };

    #[test]
    fn agents_and_plans_keep_their_places() {
        let agent = Block::Agent(Subagent {
            session: SessionId(2),
            kind: SubagentKind::Explore,
            title: "Look".into(),
            model: None,
            state: SubagentState::Done,
            doing: None,
            steps: 1,
            seconds: 1,
        });
        let plan = Block::Tool(ToolCall {
            kind: ToolKind::Plan,
            target: "Go back".into(),
            status: ToolStatus::Passed,
            note: None,
            output: ToolOutput::Markdown("# Go back".into()),
        });
        let text = |text: &str| Block::Text(text.into());
        let answer = Message {
            id: MessageId(2),
            role: Role::Assistant,
            blocks: vec![
                text("First"),
                agent.clone(),
                text("Then"),
                plan.clone(),
                text("Last"),
            ],
        };
        let mut earlier = Earlier::default();
        earlier.add([&Message::user(MessageId(1), "Go"), &answer]);
        assert_eq!(earlier.count, 2);
        let [card] = &earlier.cards[..] else {
            panic!("one message has cards");
        };
        assert_eq!(card.id, answer.id);
        assert_eq!(card.blocks, [text(""), agent, text(""), plan]);
    }
}
