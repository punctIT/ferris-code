use common::Picture;

use crate::context::{Window, typed};
use crate::provider::ChatMessage;
use crate::tools::Toolbox;
use crate::turn::{Host, Progress, Task};

const MEANWHILE: &str =
    "[The user wrote this while you were working. Follow it, then go on with what is left to do.]";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Words {
    pub turn: u64,
    pub text: String,
    pub pictures: Vec<Picture>,
}

pub(super) async fn listen(task: &Task, window: &mut Window, host: &impl Host) -> bool {
    let mut heard = false;
    while let Some(words) = host.words().await {
        let whole = task.tools.as_ref().and_then(|tools| {
            tools.now_in_turn(words.turn);
            whole(tools, &words.text, task.model.budget.most)
        });
        let whole = whole.unwrap_or(words.text);
        let message = ChatMessage::user(format!("{MEANWHILE}\n\n{whole}"));
        let message = message.with_pictures(words.pictures);
        window.push(message.clone());
        host.report(Progress::Completed(message));
        heard = true;
    }
    heard
}

fn whole(tools: &Toolbox, text: &str, most: u32) -> Option<String> {
    let grants = &tools.kit.permissions.grants;
    typed::whole(text, &tools.skills, tools.crew(), most, grants)
}
