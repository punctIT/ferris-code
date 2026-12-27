use std::time::Duration;

use agent::project::files::Undone;
use agent::provider::{ChatMessage, Failure};
use agent::subagent::left_over;
use agent::turn::{Halt, MOST_STEPS};
use common::{AllowedModels, Notice, ProviderKind, Remedy, TeamTask};

pub const NOT_STARTED: &str = "The agent can't be started.";
pub const STOPPED: &str = "The user stopped this before it finished.";
pub const STILL_GOING: &str = "This is still going on.";
const AGENTS_STOPPED: &str = "[This comes from the app: the work was stopped here, together with the agents that were still at work. They won't report.]";
pub const GONE: &str = "This agent is no longer there.";
pub const NOT_SEEN: &str = "The page can't be seen now.";
pub const NO_MODEL_FOR_AGENTS: &str = "The user chose another model for this kind of agent, but it can't be used right now. Tell the user to choose another one in Settings, and do this yourself only if it is small.";

pub fn agents_stopped(tasks: &[TeamTask]) -> ChatMessage {
    let left = left_over(tasks).map(|left| format!("\n[The shared list. {left}]"));
    ChatMessage::report(format!("{AGENTS_STOPPED}{}", left.unwrap_or_default()))
}

pub fn no_model_of_its_own(model: &str) -> String {
    format!(
        "The file of this agent asks for the model {model}, which can't be used right now. Tell the user to choose another one for it in Settings, and do this yourself only if it is small."
    )
}

pub fn no_such_model(asked: &str, known: Option<&str>) -> String {
    let known = known.map(|known| format!(" There are: {known}."));
    format!(
        "No model that can work as an agent fits \"{asked}\" right now.{} Tell the user, who can connect others in Settings > Providers. Don't send the agent with another model unless they agree.",
        known.unwrap_or_default()
    )
}

pub fn model_not_allowed(asked: &str, allowed: AllowedModels, known: Option<&str>) -> String {
    let kept = match allowed {
        AllowedModels::SameModel => "with the model",
        AllowedModels::SameProvider | AllowedModels::AnyModel => "with the provider",
    };
    let known = known.map(|known| format!(" There are: {known}."));
    format!(
        "The user lets agents work only {kept} of this conversation, and \"{asked}\" doesn't fit that.{} Tell the user, who can allow others in Settings > Agents. Don't send the agent with another model unless they agree.",
        known.unwrap_or_default()
    )
}

pub fn several_models(asked: &str, fitting: &[String]) -> String {
    const SHOWN: usize = 20;
    let names = fitting.iter().take(SHOWN).cloned().collect::<Vec<_>>();
    format!(
        "More than one model fits \"{asked}\". Send the agent again with the one the user means: {}",
        names.join(", ")
    )
}

fn notice(text: impl Into<String>, remedy: impl Into<Option<Remedy>>) -> Notice {
    Notice {
        text: text.into(),
        remedy: remedy.into(),
    }
}

pub fn no_model() -> Notice {
    let text = "There is no model to answer yet. Add an API key or sign in first.";
    notice(text, Remedy::CheckProviders)
}

pub fn other_model() -> Notice {
    let text = "This model isn't available right now. Choose another one and try again.";
    notice(text, Remedy::TryAgain)
}

pub fn no_tools(model: &str) -> Notice {
    let text = format!(
        "{model} can't open files or use other tools, so it works only in chats. Choose another model for this project."
    );
    notice(text, None)
}

pub fn not_trusted() -> Notice {
    let text = "You don't trust the folder of this session any more, so nothing was opened in it. Trust it again in Workspaces first.";
    notice(text, Remedy::TryAgain)
}

pub fn no_folder() -> Notice {
    let text = "The folder of this session can't be found. It may have been moved or deleted.";
    notice(text, Remedy::TryAgain)
}

pub fn undone(undone: &Undone) -> Notice {
    let mut text = match undone.restored.len() {
        0 => String::new(),
        1 => format!("{} is back as it was.", undone.restored[0]),
        files => format!("{files} files are back as they were."),
    };
    if !undone.restored.is_empty() {
        text += " What commands did stays.";
    }
    if !undone.left_alone.is_empty() {
        let left = undone.left_alone.join(", ");
        let what = format!("Left alone, because something else changed it since: {left}.");
        text = format!("{text} {what}").trim_start().to_owned();
    }
    notice(text, None)
}

pub fn undone_for_model(undone: &Undone) -> String {
    let files = undone.restored.join(", ");
    format!("[The user undid your changes. These files are as they were before: {files}]")
}

pub fn halted(halt: Halt) -> Notice {
    match halt {
        Halt::CutShort => notice(
            "The answer stops here because it reached the longest size allowed.",
            None,
        ),
        Halt::SaidNothing => notice("The model stopped without an answer.", Remedy::TryAgain),
        Halt::TooManySteps => notice(
            format!(
                "I stopped after {MOST_STEPS} steps. Tell me to go on, or ask for a smaller part."
            ),
            Remedy::TryAgain,
        ),
        Halt::Repeating => notice(
            "I kept doing the same thing, so I stopped. Tell me how to go on.",
            Remedy::TryAgain,
        ),
        Halt::Confused => notice(
            "The model keeps using its tools wrong. Try again, or choose another model.",
            Remedy::TryAgain,
        ),
    }
}

pub fn helper_halted(halt: Halt) -> Notice {
    let text = match halt {
        Halt::CutShort => "The report stops here because it reached the longest size allowed.",
        Halt::SaidNothing => "This agent stopped without a report.",
        Halt::TooManySteps => {
            return notice(
                format!("This agent stopped after {MOST_STEPS} steps."),
                None,
            );
        }
        Halt::Repeating => "This agent kept doing the same thing, so it stopped.",
        Halt::Confused => "The model kept using its tools wrong, so this agent stopped.",
    };
    notice(text, None)
}

pub fn explain(failure: &Failure, kind: ProviderKind, provider: &str) -> Notice {
    let text = match failure {
        Failure::KeyRejected => {
            let text = format!("{provider} didn't accept the API key.");
            return notice(text, Remedy::CheckProviders);
        }
        Failure::SignInNeeded => {
            let text = format!("Your {provider} sign-in has ended. Sign in again to go on.");
            return notice(text, Remedy::CheckProviders);
        }
        Failure::PlanUsedUp => {
            let text =
                format!("Usage limit reached. Your {provider} plan has nothing left for now.");
            return notice(text, Remedy::SeeUsage(kind));
        }
        Failure::TooLarge { .. } => {
            let text = format!(
                "Even shortened, this conversation is more than {provider} takes at once from you. Choose another model, or start a new session."
            );
            return notice(text, None);
        }
        Failure::Unreachable => format!("{provider} can't be reached."),
        Failure::Cut => format!("The connection to {provider} kept breaking."),
        Failure::LimitReached { wait: Some(wait) } => format!(
            "Your {provider} limit is used up. You can continue in about {}.",
            roughly(*wait)
        ),
        Failure::LimitReached { wait: None } => format!("Your {provider} limit is used up."),
        Failure::BadCall => {
            "The model keeps using its tools wrong. Try again, or choose another model.".into()
        }
        Failure::Declined => {
            let text = format!(
                "{provider} chose not to answer this. Say it another way, or choose another model."
            );
            return notice(text, None);
        }
        Failure::NoTools => return no_tools("This model"),
        Failure::Busy => format!("{provider} has problems right now."),
        Failure::Refused(why) => format!("{provider} couldn't answer: {why}"),
    };
    notice(text, Remedy::TryAgain)
}

fn roughly(wait: Duration) -> String {
    let minutes = wait.as_secs().div_ceil(60);
    match (minutes / 60, minutes % 60) {
        (0, 0 | 1) => "a minute".into(),
        (0, minutes) => format!("{minutes} minutes"),
        (hours, 0) => format!("{hours} h"),
        (hours, minutes) => format!("{hours} h {minutes} min"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn waits_are_easy_to_read() {
        let say = |secs| roughly(Duration::from_secs(secs));
        assert_eq!(say(20), "a minute");
        assert_eq!(say(170), "3 minutes");
        assert_eq!(say(7200), "2 h");
        assert_eq!(say(7981), "2 h 14 min");
    }
}
