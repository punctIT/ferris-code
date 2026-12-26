mod check;
mod run;

use std::time::Duration;

use common::{ProcessStatus, ToolOutput};

use crate::project::commands::{LOCK_LIMITS, LOCK_SIGNS, Running};
use crate::tools::Report;
use crate::turn::Host;
use crate::turn::step::Desk;

const MOST_LINES: usize = 200;
const MOST_TOLD: usize = 30_000;
const BETWEEN_NEWS: Duration = Duration::from_millis(200);
const TIME_TO_STOP: Duration = Duration::from_secs(5);

const NOTHING: &str = "[It wrote nothing]";
const NOTHING_NEW: &str = "[Nothing new since your last look]";
const ONLY_NEW: &str = "[Only what is new since your last look:]";

fn was_kept_out(output: &str) -> bool {
    let output = output.to_lowercase();
    LOCK_SIGNS.iter().any(|sign| output.contains(sign))
}

impl<H: Host> Desk<'_, H> {
    fn output_of(&self, running: &Running) -> String {
        let was_heard = running.was_heard();
        let output = running.unheard(self.most_bytes.min(MOST_TOLD));
        let mut told = match (output.is_empty(), was_heard) {
            (true, false) => return NOTHING.into(),
            (true, true) => return NOTHING_NEW.into(),
            (false, false) => output,
            (false, true) => format!("{ONLY_NEW}\n{output}"),
        };
        let went_well = running.status() == ProcessStatus::Exited(0);
        if running.is_locked() && !went_well && was_kept_out(&told) {
            told = format!("{told}\n{LOCK_LIMITS}");
        }
        told
    }

    fn report_on(&self, running: &Running) -> Report {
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
            content: format!("{how}\n{}", self.output_of(running)),
            failed: running.status() != ProcessStatus::Exited(0),
            note,
            pictures: Vec::new(),
            output: ToolOutput::Terminal(running.last_lines(MOST_LINES)),
        }
    }
}
