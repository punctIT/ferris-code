use std::collections::{HashMap, HashSet};

use serde_json::Value;

use crate::context::summary::clip;
use crate::provider::{Call, ChatMessage};
use crate::tools::{changed_file, gives_a_page, read_again};

pub const REMOVED: &str =
    "[This was removed to save space. Use the tool again if you still need what it said.]";
pub const OLD_PAGE: &str = "[How the page was then. It was removed: the newest look is below.]";
pub const OLD_LOOK: &str = "[An older look at this file. It was read again below.]";
pub const CUT: &str = "[Cut to save space. Use the tool again if you need the rest.]";
pub const WRITTEN: &str = "[Cut to save space. The file has all of it.]";
const LONG_PAGE: usize = 300;
const LONG_RESULT: usize = 300;
const LONG_TEXT: usize = 600;
const SHORT_TEXT: usize = 240;
const TEXTS: [&str; 3] = ["content", "old_text", "new_text"];
pub const AS_BEFORE: &str = "[Word for word what an earlier call gave, so it isn't repeated here.]";
pub const AS_LATER: &str = "[Word for word what a later call gives, so it isn't repeated here.]";
pub const OLD_REPORT: &str = "[Agents reported here. It was removed to save space.]";
pub const NO_PICTURES: &str = "[The pictures that were here were removed to save space.]";
pub const NO_ROOM: &str = "[There was no room for the picture that was here.]";

pub fn forget_old_pages(list: &mut [ChatMessage]) {
    let calls = list.iter().flat_map(ChatMessage::calls);
    let pages = calls.filter(|call| gives_a_page(call));
    let pages: Vec<String> = pages.map(|call| call.id.clone()).collect();
    let shows = |message: &ChatMessage| matches!(message, ChatMessage::Tool { call, content, failed: false, .. } if content.len() > LONG_PAGE && pages.contains(call));
    let newest = list.iter().rposition(shows).unwrap_or_default();
    for message in list[..newest].iter_mut().filter(|message| shows(message)) {
        if let ChatMessage::Tool {
            content, pictures, ..
        } = message
        {
            *content = OLD_PAGE.into();
            pictures.clear();
        }
    }
}

pub fn forget_old_looks(list: &mut [ChatMessage]) {
    let calls = list.iter().flat_map(ChatMessage::calls);
    let calls: HashMap<String, Call> = calls.map(|c| (c.id.clone(), c.clone())).collect();
    let mut later: Vec<&Call> = Vec::new();
    for message in list.iter_mut().rev() {
        let ChatMessage::Tool {
            call,
            content,
            failed: false,
            ..
        } = message
        else {
            continue;
        };
        let Some(call) = calls.get(call) else {
            continue;
        };
        if content.len() > LONG_RESULT && later.iter().any(|later| read_again(call, later)) {
            *content = OLD_LOOK.into();
        }
        later.push(call);
    }
}

pub fn forget_written(message: &mut ChatMessage) {
    let ChatMessage::Assistant {
        calls,
        original: None,
        ..
    } = message
    else {
        return;
    };
    for call in calls.iter_mut().filter(|call| changed_file(call).is_some()) {
        let Some(mut input) = call.input() else {
            continue;
        };
        let mut is_shorter = false;
        for name in TEXTS {
            if let Some(Value::String(text)) = input.get_mut(name)
                && text.len() > LONG_TEXT
            {
                *text = format!("{}\n{WRITTEN}", clip(text, SHORT_TEXT));
                is_shorter = true;
            }
        }
        if is_shorter {
            call.arguments = input.to_string();
        }
    }
}

pub fn say_once(list: &mut [ChatMessage], instead: &str) {
    let mut said = HashSet::new();
    let mut places: Vec<usize> = (0..list.len()).collect();
    if instead == AS_LATER {
        places.reverse();
    }
    places.retain(|place| match &list[*place] {
        ChatMessage::Tool {
            content, pictures, ..
        } => pictures.is_empty() && content.len() > LONG_RESULT && !said.insert(content.as_str()),
        _ => false,
    });
    for place in places {
        if let ChatMessage::Tool { content, .. } = &mut list[place] {
            *content = instead.into();
        }
    }
}
