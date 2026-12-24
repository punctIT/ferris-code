use crate::provider::ChatMessage;

const NOTE: &str = "[The user asks this in a side chat, next to the work above. Answer only this question, briefly, from what you know from above. You may still look at files, search and read web pages, but don't change or run anything, and don't go on with the work: it goes on without this chat, and nothing said here is added to it.]";

pub fn beside(context: Vec<ChatMessage>, own: Vec<ChatMessage>) -> Vec<ChatMessage> {
    let mut talk = context;
    let start = talk.len();
    for message in own {
        match message {
            ChatMessage::User { .. } => talk.push(message),
            ChatMessage::Assistant { content, .. } if !content.trim().is_empty() => {
                match talk[start..].last_mut() {
                    Some(ChatMessage::Assistant { content: said, .. }) => {
                        *said = format!("{said}\n\n{content}");
                    }
                    _ => talk.push(ChatMessage::assistant(content)),
                }
            }
            _ => {}
        }
    }
    if let Some(ChatMessage::User { content, .. }) = talk[start..].last_mut() {
        *content = format!("{NOTE}\n\n{content}");
    }
    talk
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::provider::Call;

    #[test]
    fn a_side_chat_comes_after_the_work_and_carries_only_words() {
        let calling = ChatMessage::Assistant {
            content: "Looking".into(),
            calls: vec![Call {
                id: "1".into(),
                name: "read_file".into(),
                arguments: "{}".into(),
            }],
            original: None,
        };
        let found = ChatMessage::Tool {
            call: "1".into(),
            content: "2 + 2".into(),
            failed: false,
            pictures: Vec::new(),
        };
        let work = vec![ChatMessage::user("Fix it"), calling.clone(), found.clone()];
        let own = vec![
            ChatMessage::user("Which file?"),
            calling,
            found,
            ChatMessage::assistant("sum.txt"),
            ChatMessage::user("Why?"),
        ];
        let talk = beside(work.clone(), own);
        assert_eq!(talk[..3], work);
        assert_eq!(talk[3], ChatMessage::user("Which file?"));
        assert_eq!(talk[4], ChatMessage::assistant("Looking\n\nsum.txt"));
        assert_eq!(talk[5], ChatMessage::user(format!("{NOTE}\n\nWhy?")));
        assert_eq!(talk.len(), 6);
        assert_eq!(beside(work.clone(), Vec::new()), work);
    }
}
