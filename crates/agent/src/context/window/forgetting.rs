use std::collections::HashSet;

use crate::provider::ChatMessage;
use crate::tools::gives_a_page;

pub const REMOVED: &str =
    "[This was removed to save space. Use the tool again if you still need what it said.]";
pub const OLD_PAGE: &str = "[How the page was then. It was removed: the newest look is below.]";
const LONG_PAGE: usize = 300;
const LONG_RESULT: usize = 300;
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
