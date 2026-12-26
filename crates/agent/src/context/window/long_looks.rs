use std::collections::HashSet;

use crate::context::summary::clip;
use crate::context::window::forgetting::CUT;
use crate::provider::{Call, ChatMessage};
use crate::tools::{can_look_again, changed_file};

const FRESH_STEPS: usize = 6;
const LONG: usize = 4000;
const KEPT: usize = 800;
const WORTH_IT: usize = 8000;

pub fn forget_long_looks(list: &mut [ChatMessage]) {
    let steps = list.iter().enumerate().rev();
    let mut steps = steps.filter(|(_, message)| !message.calls().is_empty());
    let Some((fresh, _)) = steps.nth(FRESH_STEPS - 1) else {
        return;
    };
    let calls = || list.iter().flat_map(ChatMessage::calls);
    let works_on: HashSet<String> = calls().filter_map(changed_file).collect();
    let looks = calls().filter(|call| can_look_again(call) && !is_about(call, &works_on));
    let looks: HashSet<String> = looks.map(|call| call.id.clone()).collect();
    let is_long = |message: &&mut ChatMessage| {
        matches!(message, ChatMessage::Tool { call, content, pictures, failed: false }
            if content.len() > LONG && pictures.is_empty() && looks.contains(call))
    };
    let mut long: Vec<&mut ChatMessage> = list[..fresh].iter_mut().filter(is_long).collect();
    let saved: usize = long.iter().map(|m| m.content().len() - KEPT).sum();
    if saved < WORTH_IT {
        return;
    }
    for message in &mut long {
        if let ChatMessage::Tool { content, .. } = message {
            *content = format!("{}\n{CUT}", clip(content, KEPT));
        }
    }
}

fn is_about(call: &Call, files: &HashSet<String>) -> bool {
    let input = call.input();
    let path = input.as_ref().and_then(|input| input["path"].as_str());
    path.is_some_and(|path| files.contains(path))
}
