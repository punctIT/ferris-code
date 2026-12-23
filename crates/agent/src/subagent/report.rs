use crate::prompts::markdown::shorten;
use crate::provider::Failure;
use crate::turn::{Done, Halt, Outcome};

pub(super) fn report(result: &Result<Outcome, Failure>, most_bytes: usize) -> Done {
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
        Failure::LimitReached { .. } => "the limit of the provider is used up.",
        Failure::TooLarge => "the work didn't fit in its context. Give it a smaller piece.",
        Failure::Declined => "the model chose not to do this.",
        Failure::BadCall => "it kept using its tools wrong.",
        Failure::NoTools => "its model can't use tools. Another one can be chosen in Settings.",
        Failure::Refused(why) => why,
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
