mod check;
mod ended;
mod follow;
mod needs_more;
mod run;

use std::time::Duration;

use common::{ProcessStatus, ToolOutput};

use crate::project::commands::{LOCK_LIMITS, Running};
use crate::tools::Report;
use crate::turn::step::commands::needs_more::was_kept_out;

pub(in crate::turn) use ended::tell_the_end;

const MOST_LINES: usize = 200;
const MOST_WHEN_WELL: usize = 10_000;
const MOST_WHEN_BADLY: usize = 20_000;
const BETWEEN_NEWS: Duration = Duration::from_millis(200);
const TIME_TO_STOP: Duration = Duration::from_secs(5);

const NOTHING: &str = "[It wrote nothing]";
const NOTHING_NEW: &str = "[Nothing new since your last look]";
const ONLY_NEW: &str = "[Only what is new since your last look:]";

fn output_of(running: &Running, most_bytes: usize) -> String {
    let was_heard = running.was_heard();
    let went_well = running.status() == ProcessStatus::Exited(0);
    let most = if went_well {
        MOST_WHEN_WELL
    } else {
        MOST_WHEN_BADLY
    };
    let output = running.unheard(most_bytes.min(most));
    let mut told = match (output.is_empty(), was_heard) {
        (true, false) => return NOTHING.into(),
        (true, true) => return NOTHING_NEW.into(),
        (false, false) => output,
        (false, true) => format!("{ONLY_NEW}\n{output}"),
    };
    if let Some(wish) = running.wish() {
        told = format!("{told}\n[{}.]\n{LOCK_LIMITS}", wish.tried);
    } else if running.may_leave_the_lock() && !went_well && was_kept_out(&told, running) {
        told = format!("{told}\n{LOCK_LIMITS}");
    }
    told
}

fn report_on(running: &Running, most_bytes: usize) -> Report {
    let (how, note) = match running.status() {
        ProcessStatus::Running => {
            let seconds = running.elapsed().as_secs();
            let how = format!("It is still running, for {seconds} seconds.");
            (how, Some("Still running".into()))
        }
        ProcessStatus::Stopped => ("It was stopped.".into(), Some("Stopped".into())),
        ProcessStatus::Exited(0) => ("Exit code 0".into(), None),
        ProcessStatus::Exited(code) => {
            let note = format!("exit code {code}");
            (format!("Exit code {code}"), Some(note))
        }
    };
    Report {
        content: format!("{how}\n{}", output_of(running, most_bytes)),
        failed: running.status() != ProcessStatus::Exited(0),
        note,
        pictures: Vec::new(),
        output: ToolOutput::Terminal(running.last_lines(MOST_LINES)),
    }
}
