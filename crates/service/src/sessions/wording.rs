use std::time::Duration;

use agent::files::Undone;
use agent::provider::Failure;
use agent::turn::Halt;
use common::{Notice, Remedy};

pub const NOT_STARTED: &str = "The agent can't be started.";
pub const NO_MODEL_FOR_AGENTS: &str = "The user chose another model for this kind of agent, but it can't be used right now. Tell the user to choose another one in Settings, and do this yourself only if it is small.";

pub fn no_model_of_its_own(model: &str) -> String {
    format!(
        "The file of this agent asks for the model {model}, which can't be used right now. Tell the user to choose another one for it in Settings, and do this yourself only if it is small."
    )
}

fn notice(text: impl Into<String>, remedy: impl Into<Option<Remedy>>) -> Notice {
    Notice {
        text: text.into(),
        remedy: remedy.into(),
    }
}

pub fn no_model() -> Notice {
    let text = "There is no model to answer yet. Add an API key first.";
    notice(text, Remedy::CheckProviders)
}

pub fn other_model() -> Notice {
    let text = "This model isn't available right now. Choose another one and try again.";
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
            "I stopped after 50 steps. Tell me to go on, or ask for a smaller part.",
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
        Halt::TooManySteps => "This agent stopped after 50 steps.",
        Halt::Repeating => "This agent kept doing the same thing, so it stopped.",
        Halt::Confused => "The model kept using its tools wrong, so this agent stopped.",
    };
    notice(text, None)
}

pub fn explain(failure: &Failure, provider: &str) -> Notice {
    let text = match failure {
        Failure::KeyRejected => {
            let text = format!("{provider} didn't accept the API key.");
            return notice(text, Remedy::CheckProviders);
        }
        Failure::TooLarge => {
            let text = format!("This message is too long for your {provider} plan.");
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
