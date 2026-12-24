use crate::provider::ChatMessage;

pub(crate) fn without_calls(talk: Vec<ChatMessage>) -> Vec<ChatMessage> {
    let mut seen = Vec::new();
    let mut plain = Vec::with_capacity(talk.len());
    for message in talk {
        match message {
            ChatMessage::Tool { pictures, .. } => seen.extend(pictures),
            ChatMessage::Assistant { content, calls, .. } if !calls.is_empty() => {
                if !content.trim().is_empty() {
                    plain.push(ChatMessage::assistant(content));
                }
            }
            ChatMessage::User { content, pictures } => {
                seen.extend(pictures);
                let pictures = std::mem::take(&mut seen);
                plain.push(ChatMessage::User { content, pictures });
            }
            other => plain.push(other),
        }
    }
    plain
}

#[cfg(test)]
mod tests {
    use common::Picture;

    use super::*;
    use crate::provider::Call;

    #[test]
    fn a_made_picture_goes_with_the_next_question() {
        let picture = Picture {
            file: "1/a.png".into(),
            name: "crab".into(),
            width: 8,
            height: 8,
        };
        let call = Call {
            id: "1".into(),
            name: "make_picture".into(),
            arguments: "{}".into(),
        };
        let made = ChatMessage::Tool {
            call: "1".into(),
            content: "Done".into(),
            failed: false,
            pictures: vec![picture.clone()],
        };
        let calling = |content: &str| ChatMessage::Assistant {
            content: content.into(),
            calls: vec![call.clone()],
            original: None,
        };
        let (draw, blue) = (ChatMessage::user("Draw"), ChatMessage::user("Is it blue?"));
        let here = ChatMessage::assistant("Here");
        let talk = vec![draw.clone(), calling(""), made, here.clone(), blue.clone()];
        let blue = blue.with_pictures(vec![picture]);
        assert_eq!(without_calls(talk), [draw.clone(), here.clone(), blue]);
        let talk = vec![draw.clone(), calling("Here")];
        assert_eq!(without_calls(talk), [draw, here]);
    }
}
