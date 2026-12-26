use crate::prompts::markdown::shorten;
use crate::provider::Failure;
use crate::subagent::running::team::Returned;
use crate::turn::{Done, Halt, Outcome};

const WROTE: &str = ", after the user wrote to it";

pub(crate) fn report(result: &Result<Outcome, Failure>, most_bytes: usize) -> Done {
    let outcome = match result {
        Ok(outcome) => outcome,
        Err(failure) => return Done::badly(format!("The agent couldn't do it: {}", why(failure))),
    };
    let said = shorten(outcome.said.trim(), most_bytes);
    let Some(halt) = outcome.halt else {
        return Done::well(said);
    };
    let why = unfinished(halt);
    Done::badly(if said.is_empty() {
        format!("{why} It reported nothing.")
    } else {
        format!("{why} This is the last thing it said:\n{said}")
    })
}

pub(in crate::subagent) fn reports_in_one(
    returned: &[Returned],
    still_away: usize,
    most_bytes: usize,
) -> String {
    let whose = match returned.len() {
        1 => "an agent that you sent is back",
        _ => "agents that you sent are back",
    };
    let mut whole = format!("[This comes from the app, not from the user: {whose}.]");
    let share = most_bytes / returned.len().max(1);
    for back in returned {
        let said = back.done.as_ref().map_or("", |done| &done.content);
        let said = shorten(said, share);
        let why = if back.for_the_user { WROTE } else { "" };
        whole += &format!("\n\n[Report of \"{}\"{why}]\n{said}", back.title);
    }
    if still_away > 0 {
        whole += &format!("\n\n[Still at work: {still_away}]");
    }
    whole
}

fn unfinished(halt: Halt) -> &'static str {
    match halt {
        Halt::CutShort => "The report of the agent was cut short.",
        Halt::SaidNothing => "The agent stopped without a report.",
        Halt::TooManySteps => "The agent used up its steps before it was done.",
        Halt::Repeating => "The agent kept doing the same thing, so it was stopped.",
        Halt::Confused => "The agent kept using its tools wrong, so it was stopped.",
    }
}

fn why(failure: &Failure) -> &str {
    match failure {
        Failure::LimitReached { .. } | Failure::PlanUsedUp => {
            "the limit of the provider is used up."
        }
        Failure::TooLarge => "the work didn't fit in its context. Give it a smaller piece.",
        Failure::Declined => "the model chose not to do this.",
        Failure::BadCall => "it kept using its tools wrong.",
        Failure::NoTools => "its model can't use tools. Another one can be chosen in Settings.",
        Failure::Refused(why) => why,
        Failure::SignInNeeded => "the user has to sign in again in Settings.",
        Failure::Unreachable | Failure::Cut | Failure::Busy | Failure::KeyRejected => {
            "the model couldn't be reached."
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ended(said: &str, halt: Option<Halt>) -> Done {
        let outcome = Outcome {
            said: said.into(),
            halt,
            ..Outcome::default()
        };
        report(&Ok(outcome), 1000)
    }

    #[test]
    fn an_unfinished_report_says_so() {
        let whole = ended(" Found it in src/a.rs:3\n", None);
        assert_eq!(
            (whole.content.as_str(), whole.failed),
            ("Found it in src/a.rs:3", false)
        );
        let part = ended("Looking in src", Some(Halt::TooManySteps));
        assert!(part.failed && part.content.contains("used up its steps"));
        assert!(part.content.ends_with("Looking in src"));
        let nothing = ended("", Some(Halt::SaidNothing));
        assert!(nothing.content.contains("reported nothing"));
        let failed = report(&Err(Failure::TooLarge), 1000);
        assert!(failed.failed && failed.content.contains("smaller piece"));
        assert!(ended(&"long line\n".repeat(500), None).content.len() < 1100);
    }
}
