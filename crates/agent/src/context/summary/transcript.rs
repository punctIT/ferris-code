use std::collections::HashMap;
use std::fmt::Write;

use crate::context::summary::clip;
use crate::provider::ChatMessage;
use crate::tools::PROPOSE_PLAN;

const LONGEST_PLAN: usize = 4000;
const CLIPS: [Clips; 5] = [
    Clips::new(4000, usize::MAX),
    Clips::new(1200, usize::MAX),
    Clips::new(400, 4000),
    Clips::new(120, 1500),
    Clips::new(120, 400),
];

#[derive(Clone, Copy)]
struct Clips {
    results: usize,
    words: usize,
}

impl Clips {
    const fn new(results: usize, words: usize) -> Self {
        Self { results, words }
    }
}

pub(super) fn tell(old: &[ChatMessage], room: usize) -> String {
    let mut told = String::new();
    for clips in CLIPS {
        told = tell_with(old, clips);
        if told.len() <= room {
            return told;
        }
    }
    clip(&told, room)
}

fn tell_with(old: &[ChatMessage], clips: Clips) -> String {
    let mut told = String::new();
    let mut names = HashMap::new();
    for message in old {
        let content = message.content().trim();
        match message {
            ChatMessage::System { .. } => {}
            ChatMessage::Summary { .. } => {
                let _ = writeln!(told, "[Earlier notes]\n{content}\n");
            }
            ChatMessage::Report { .. } => {
                let _ = writeln!(told, "[Agents]\n{}\n", clip(content, clips.results));
            }
            ChatMessage::User { pictures, .. } => {
                let _ = writeln!(told, "[User]\n{}\n", clip(content, clips.words));
                for picture in pictures {
                    let _ = writeln!(told, "[The user showed a picture: {}]\n", picture.name);
                }
            }
            ChatMessage::Assistant { calls, .. } => {
                if !content.is_empty() {
                    let _ = writeln!(told, "[Assistant]\n{}\n", clip(content, clips.words));
                }
                for call in calls {
                    names.insert(call.id.as_str(), call.name.as_str());
                    let most = if call.name == PROPOSE_PLAN {
                        LONGEST_PLAN
                    } else {
                        clips.results
                    };
                    let input = clip(&call.arguments, most);
                    let _ = writeln!(told, "[Assistant uses {}]\n{input}\n", call.name);
                }
            }
            ChatMessage::Tool { call, .. } => {
                let name = names.get(call.as_str()).unwrap_or(&"the tool");
                let _ = writeln!(
                    told,
                    "[Result of {name}]\n{}\n",
                    clip(content, clips.results)
                );
            }
        }
    }
    told.truncate(told.trim_end().len());
    told
}
