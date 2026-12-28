mod leaving_out;
mod long_looks;
mod parting;

use super::*;
use crate::context::window::forgetting::{CUT, NO_ROOM, OLD_LOOK, OLD_PAGE, REMOVED, WRITTEN};
use crate::provider::{Call, Original};

fn fit(most: u32, talk: &[ChatMessage]) -> Vec<ChatMessage> {
    let window = Window::new(talk.to_vec(), Budget::of(most), &[]);
    window.messages().to_vec()
}

fn system() -> ChatMessage {
    ChatMessage::system("Be brief.")
}

fn step(id: &str, size: usize) -> [ChatMessage; 2] {
    [
        ChatMessage::Assistant {
            content: String::new(),
            calls: vec![Call {
                id: id.into(),
                name: "read_file".into(),
                arguments: format!(r#"{{"path":"{id}"}}"#),
            }],
            original: None,
        },
        ChatMessage::Tool {
            call: id.into(),
            content: format!("{id}{}", "x".repeat(size.saturating_sub(id.len()))),
            failed: false,
            pictures: Vec::new(),
        },
    ]
}

fn calls_have_results(list: &[ChatMessage]) -> bool {
    let made = list.iter().flat_map(ChatMessage::calls).map(|c| &c.id);
    let answered = list.iter().filter_map(|m| match m {
        ChatMessage::Tool { call, .. } => Some(call),
        _ => None,
    });
    made.eq(answered)
}
