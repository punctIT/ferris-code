use crate::context::summary;
use crate::context::window::Window;
use crate::context::window::forgetting::{
    CUT, NO_PICTURES, NO_ROOM, OLD_REPORT, REMOVED, forget_written,
};
use crate::provider::ChatMessage;

const SHORT: usize = 600;
const LEAST_KEPT: usize = 400;

impl Window {
    pub(super) fn squeeze(&self, list: &mut [ChatMessage], size: &mut u32, most: u32) {
        for message in list.iter_mut() {
            if *size <= most {
                return;
            }
            let before = self.tokens_in(message);
            if let ChatMessage::Tool {
                content, pictures, ..
            } = message
                && !pictures.is_empty()
            {
                pictures.clear();
                *content = format!("{content}\n{NO_ROOM}").trim_start().to_owned();
            }
            *size = *size - before + self.tokens_in(message);
        }
        while *size > most {
            let results = list
                .iter_mut()
                .filter(|m| matches!(m, ChatMessage::Tool { .. } | ChatMessage::Report { .. }));
            let Some(longest) = results.max_by_key(|m| m.content().len()) else {
                return;
            };
            let before = self.tokens_in(longest);
            let (ChatMessage::Tool { content, .. } | ChatMessage::Report { content }) = longest
            else {
                return;
            };
            if content.len() <= LEAST_KEPT {
                return;
            }
            *content = summary::clip(content, content.len() / 4 * 3);
            *size = *size - before + self.tokens_in(longest);
        }
    }

    pub(super) fn forget_results(&self, list: &mut [ChatMessage], size: &mut u32, room: u32) {
        for message in list.iter_mut() {
            if *size <= room {
                return;
            }
            let before = self.tokens_in(message);
            forget_written(message);
            if let ChatMessage::Tool { content, .. } | ChatMessage::Report { content } = message
                && content.len() > SHORT * 2
            {
                *content = format!("{}\n{CUT}", summary::clip(content, SHORT));
            }
            *size = *size - before + self.tokens_in(message);
        }
        for message in list {
            if *size <= room {
                return;
            }
            let before = self.tokens_in(message);
            match message {
                ChatMessage::Tool {
                    content, pictures, ..
                } if content.len() > REMOVED.len() || !pictures.is_empty() => {
                    pictures.clear();
                    *content = REMOVED.into();
                }
                ChatMessage::Report { content } if content.len() > OLD_REPORT.len() => {
                    *content = OLD_REPORT.into();
                }
                ChatMessage::User { content, pictures } if !pictures.is_empty() => {
                    pictures.clear();
                    *content = format!("{content}\n{NO_PICTURES}").trim_start().to_owned();
                }
                _ => continue,
            }
            *size = *size - before + self.tokens_in(message);
        }
    }
}
