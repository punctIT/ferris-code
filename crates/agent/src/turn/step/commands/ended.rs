use common::{ProcessStatus, ToolKind};

use crate::context::Budget;
use crate::project::commands::Ended;
use crate::tools::{clip, in_one_line, most_bytes};
use crate::turn::Host;
use crate::turn::step::commands::report_on;
use crate::turn::step::tool_card::Card;

const ENOUGH_WHEN_WELL: usize = 2000;
const ENOUGH_WHEN_BAD: usize = 8000;
const LONGEST_NAME: usize = 200;

pub(in crate::turn) fn tell_the_end(ended: &Ended, budget: Budget, host: &impl Host) -> String {
    let status = ended.running.status();
    let most = match status {
        ProcessStatus::Exited(0) => ENOUGH_WHEN_WELL,
        _ => ENOUGH_WHEN_BAD,
    };
    let report = report_on(&ended.running, most.min(most_bytes(budget.most)));
    let command = in_one_line(&ended.command);
    let how = match status {
        ProcessStatus::Stopped => "was stopped, not by you,",
        _ => "ended",
    };
    let took = in_words(ended.running.elapsed().as_secs());
    let named = clip(&command, LONGEST_NAME);
    let told = format!("[Process {} {how} after {took}: {named}]", ended.id.0);
    let done = Card::new(ToolKind::Check, command, host).finish(report);
    format!("{told}\n{}", done.content)
}

fn in_words(seconds: u64) -> String {
    match (seconds / 3600, seconds / 60 % 60) {
        (0, 0) => format!("{seconds} s"),
        (0, minutes) => format!("{minutes} min"),
        (hours, minutes) => format!("{hours} h {minutes} min"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn long_times_are_told_in_hours() {
        assert_eq!(in_words(42), "42 s");
        assert_eq!(in_words(125), "2 min");
        assert_eq!(in_words(3 * 3600 + 12 * 60 + 5), "3 h 12 min");
    }
}
