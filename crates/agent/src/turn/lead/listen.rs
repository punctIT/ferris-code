use common::{Correspondent, Letter, Picture};

use crate::context::{Window, typed};
use crate::provider::ChatMessage;
use crate::subagent;
use crate::tools::Toolbox;
use crate::turn::{Host, Progress, Task};

const MEANWHILE: &str = "[The user wrote this while you were working. Nothing was stopped: do this too and finish what you had begun, unless they want something else instead.]";
const AFTERWARDS: &str = "[The user wrote this to you. Do it, then report only what is new, as it goes to the user and to the main agent.]";

const ANSWER: &str =
    "[An answer is awaited. Give it with tell_agent, or in the words you end with: they are sent.]";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Words {
    pub turn: u64,
    pub text: String,
    pub pictures: Vec<Picture>,
}

pub(in crate::turn::lead) async fn listen(
    task: &Task,
    window: &mut Window,
    host: &impl Host,
) -> bool {
    let mut heard = false;
    while let Some(words) = host.words().await {
        let whole = task.tools.as_ref().and_then(|tools| {
            if tools.talks_to_the_user() {
                tools.now_in_turn(words.turn);
            }
            whole(tools, &words.text, task.model.budget.most)
        });
        let whole = whole.unwrap_or(words.text);
        let is_helper = task.tools.as_ref().is_some_and(|t| !t.talks_to_the_user());
        let when = if is_helper && is_answered(window) {
            AFTERWARDS
        } else {
            MEANWHILE
        };
        let message = ChatMessage::user(format!("{when}\n\n{whole}"));
        let message = message.with_pictures(words.pictures);
        if let Some(tools) = &task.tools {
            tools.mail().heard_the_user();
        }
        window.push(message.clone());
        host.report(Progress::Completed(message));
        heard = true;
    }
    heard
}

pub(in crate::turn::lead) fn is_answered(window: &Window) -> bool {
    let last = window.messages().last();
    last.is_some_and(
        |last| matches!(last, ChatMessage::Assistant { calls, .. } if calls.is_empty()),
    )
}

pub(in crate::turn::lead) fn asks_for_agents(talk: &[ChatMessage]) -> bool {
    let newest = talk.iter().rev();
    let mut newest = newest.take_while(|message| matches!(message, ChatMessage::User { .. }));
    newest.any(|message| subagent::asks_for_agents(message.content()))
}

pub(in crate::turn::lead) fn aloud(letters: &[Letter], waits: bool) -> String {
    let letters = letters.iter().map(|letter| {
        let who = match &letter.from {
            Correspondent::Agent(name) => format!("the agent \"{name}\""),
            _ => "the main agent".into(),
        };
        format!("[A message from {who}, not from the user]\n{}", letter.text)
    });
    let end = waits.then(|| ANSWER.to_owned());
    letters.chain(end).collect::<Vec<_>>().join("\n\n")
}

fn whole(tools: &Toolbox, text: &str, most: u32) -> Option<String> {
    let permissions = &tools.kit.permissions;
    typed::whole(text, &tools.skills, tools.crew(), most, permissions)
}
