use std::fmt::Write;

use sha2::{Digest, Sha256};

use crate::provider::ChatMessage;

const TOLD_APART_BY: usize = 2;
const BYTES: usize = 16;

pub(in crate::provider) fn mark_of(talk: &[ChatMessage]) -> String {
    let mut sum = Sha256::new();
    for message in talk.iter().take(TOLD_APART_BY) {
        sum.update(message.content().as_bytes());
        sum.update([0]);
    }
    let sum = sum.finalize();
    sum.iter()
        .take(BYTES)
        .fold(String::new(), |mut mark, byte| {
            let _ = write!(mark, "{byte:02x}");
            mark
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_conversation_keeps_its_mark_while_it_grows() {
        let start = [
            ChatMessage::system("Be brief."),
            ChatMessage::user("The key is in vault.txt"),
        ];
        let later = [&start[..], &[ChatMessage::assistant("I see.")]].concat();
        let mark = mark_of(&start);
        assert_eq!(mark, mark_of(&later));
        assert!(mark.len() == 32 && mark.bytes().all(|b| b.is_ascii_hexdigit()));
        let other = [start[0].clone(), ChatMessage::user("Something else")];
        assert_ne!(mark, mark_of(&other));
    }
}
