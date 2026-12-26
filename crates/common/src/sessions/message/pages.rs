use crate::{Block, Message, Role, ToolOutput};

const PAGE: usize = 48 * 1024;
const MOST_MESSAGES: usize = 40;
const LEAST: usize = 100;

pub fn start_of_page<'a, M>(messages: M) -> usize
where
    M: IntoIterator<Item = &'a Message>,
    M::IntoIter: DoubleEndedIterator + ExactSizeIterator,
{
    let mut size = 0;
    for (count, (place, message)) in messages.into_iter().enumerate().rev().enumerate() {
        size += size_of(message);
        let is_full = size >= PAGE || count + 1 >= MOST_MESSAGES;
        if is_full && message.role == Role::User {
            return place;
        }
    }
    0
}

fn size_of(message: &Message) -> usize {
    message.blocks.iter().map(size_of_block).sum()
}

fn size_of_block(block: &Block) -> usize {
    let words = match block {
        Block::Text(text) => text.len(),
        Block::Thoughts(thoughts) => thoughts.text.len(),
        Block::Code { code, .. } => code.len(),
        Block::Tool(call) => size_of_output(&call.output),
        Block::Letter(letter) => letter.text.len(),
        Block::Notice(notice) => notice.text.len(),
        Block::Tasks(tasks) => tasks.len() * LEAST,
        Block::Picture(_) | Block::Agent(_) => 0,
    };
    LEAST + words
}

fn size_of_output(output: &ToolOutput) -> usize {
    match output {
        ToolOutput::Diff(diff) => diff.lines.iter().map(|line| line.text.len()).sum(),
        ToolOutput::Terminal(lines) | ToolOutput::Text(lines) => {
            lines.iter().map(String::len).sum()
        }
        ToolOutput::Markdown(text) => text.len(),
        ToolOutput::Picture(_) | ToolOutput::None => 0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::MessageId;

    fn talk(sizes: &[usize]) -> Vec<Message> {
        let turns = (1..).step_by(2).zip(sizes);
        let turns = turns.flat_map(|(id, size)| {
            let answer = Message {
                id: MessageId(id + 1),
                role: Role::Assistant,
                blocks: vec![Block::Text("a".repeat(*size))],
            };
            [Message::user(MessageId(id), "Go on"), answer]
        });
        turns.collect()
    }

    #[test]
    fn a_page_begins_with_a_question() {
        assert_eq!(start_of_page(&talk(&[])), 0);
        assert_eq!(start_of_page(&talk(&[900; 8])), 0);
        assert_eq!(start_of_page(&talk(&[PAGE, 10, PAGE, 10])), 4);
        assert_eq!(start_of_page(&talk(&[10, PAGE, 10, 10])), 2);
        assert_eq!(start_of_page(&talk(&[10; 50])), 100 - MOST_MESSAGES);
    }
}
