use std::io;
use std::time::Duration;

use common::{ProcessStatus, ToolKind, ToolOutput, ToolStatus};
use tokio::select;
use tokio::time::{Instant, sleep, sleep_until, timeout};

use crate::project::commands::{Reach, Running, lock_is_ready};
use crate::project::workspace::plain;
use crate::tools::{CheckCommand, Report, RunCommand, in_one_line};
use crate::turn::step::tool_card::{Card, Yes};
use crate::turn::step::{Desk, Done, apart};
use crate::turn::{Attention, Host};

const MOST_LINES: usize = 200;
const BETWEEN_NEWS: Duration = Duration::from_millis(200);
const FIRST_LOOK: Duration = Duration::from_secs(2);
const TIME_TO_STOP: Duration = Duration::from_secs(5);

const FIRST_TIME: &str = "Getting this folder ready, so commands can't write outside it. It takes a while only the first time.";
const WANTED_ELSEWHERE: &str =
    "The user has written to you, so you don't wait for this command any more. It goes on";
const KEPT_OUT: &str = "\n[It couldn't write outside the project or in .git. If it needs that, run it again with outside.]";
const SIGNS: [&str; 9] = [
    "denied",
    "eacces",
    "eperm",
    "errno 13",
    "os error 5",
    "unauthorizedaccess",
    "win32 error 5",
    "winerror 5",
    "not permitted",
];

fn was_kept_out(output: &str) -> bool {
    let output = output.to_lowercase();
    SIGNS.iter().any(|sign| output.contains(sign))
}

fn cant_start(err: &io::Error, reach: Reach) -> String {
    match reach {
        Reach::Project => {
            format!(
                "The command can't be kept in the project folder: {err}. Run it again with outside."
            )
        }
        Reach::Everything => format!("The command can't be started: {err}."),
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Wait {
    Ended,
    TooLong,
    Interrupted,
}

struct Held(Option<Running>);

impl Held {
    fn release(mut self) -> Option<Running> {
        self.0.take()
    }
}

impl Drop for Held {
    fn drop(&mut self) {
        if let Some(running) = &self.0 {
            running.stop();
        }
    }
}

impl<H: Host> Desk<'_, H> {
    pub(super) async fn run(&self, wanted: RunCommand) -> Done {
        let kit = &self.tools.kit;
        let mut card = Card::new(ToolKind::Command, wanted.in_one_line(), self.host);
        let locked = kit.permissions.locks_commands() && !wanted.outside;
        let reach = if locked {
            Reach::Project
        } else {
            Reach::Everything
        };
        let verdict = kit.permissions.run(&wanted.command, locked);
        let command = wanted.command.clone();
        match card.agree(verdict, command.clone(), ToolOutput::None).await {
            Ok(Yes::InSession | Yes::Always) => {
                kit.permissions.always_allow(&command, locked);
            }
            Ok(Yes::ByRule | Yes::Once) => {}
            Err(done) => return done,
        }
        if wanted.background && !kit.commands.has_room() {
            let why = "Too many commands are running in the background. Stop one first.";
            return card.finish(Report::failed(why));
        }
        let _seat = kit.commands.seat().await;
        card.show(ToolStatus::Running);
        let folder = plain(self.tools.boundary.root());
        if locked && !lock_is_ready(&folder) {
            card.show_output(ToolOutput::Terminal(vec![FIRST_TIME.into()]));
        }
        let started = apart(move || {
            let running = Running::start(&command, &folder, reach);
            let running = running.map_err(|err| cant_start(&err, reach))?;
            Ok(Held(Some(running)))
        });
        let held = match started.await {
            Ok(held) => held,
            Err(why) => return card.finish(Report::failed(why)),
        };
        let Some(running) = held.0.clone() else {
            return card.finish(Report::failed("The command can't be started."));
        };
        let longest = if wanted.background {
            FIRST_LOOK
        } else {
            wanted.longest()
        };
        let ended = self.follow(&running, longest, &mut card).await;
        let leaves = ended == Wait::Interrupted && kit.commands.has_room();
        if leaves || (ended == Wait::TooLong && wanted.background) {
            held.release();
            let how = if leaves { WANTED_ELSEWHERE } else { "It runs" };
            let id = kit.commands.keep(&wanted.command, running.clone());
            let wrote = self.output_of(&running);
            return card.finish(Report {
                content: format!("{how} in the background as process {}.\n{wrote}", id.0),
                failed: false,
                note: Some("In the background".into()),
                pictures: Vec::new(),
                output: ToolOutput::Terminal(running.last_lines(MOST_LINES)),
            });
        }
        if ended == Wait::Ended {
            let mut report = self.report_on(&running);
            if locked && report.failed && was_kept_out(&report.content) {
                report.content.push_str(KEPT_OUT);
            }
            return card.finish(report);
        }
        running.stop();
        let _ = timeout(TIME_TO_STOP, running.ended()).await;
        let seconds = longest.as_secs();
        let mut report = self.report_on(&running);
        report.content = format!(
            "It was stopped because it didn't end in {seconds} seconds.\n{}",
            self.output_of(&running)
        );
        report.note = Some(format!("Stopped after {seconds} s"));
        card.finish(report)
    }

    async fn follow(&self, running: &Running, longest: Duration, card: &mut Card<'_, H>) -> Wait {
        let end = Instant::now() + longest;
        let mut news = running.news();
        while running.status().is_running() {
            card.show_output(ToolOutput::Terminal(running.last_lines(MOST_LINES)));
            let may_leave = self.tools.kit.commands.has_room();
            select! {
                biased;
                () = sleep_until(end) => return Wait::TooLong,
                _ = news.changed() => {}
                () = self.host.called(Attention::Busy), if may_leave => return Wait::Interrupted,
            }
            if running.status().is_running() {
                sleep(BETWEEN_NEWS).await;
            }
            news.mark_unchanged();
        }
        Wait::Ended
    }

    pub(super) async fn check(&self, wanted: &CheckCommand) -> Done {
        let found = self.tools.kit.commands.find(wanted.process());
        let Some((command, running)) = found else {
            let id = wanted.process().0;
            return Done::badly(format!("There is no process {id}."));
        };
        let mut card = Card::new(ToolKind::Check, in_one_line(&command), self.host);
        card.show(ToolStatus::Running);
        let wait = if wanted.stop {
            running.stop();
            TIME_TO_STOP
        } else {
            wanted.wait()
        };
        let _ = timeout(wait, running.ended()).await;
        let mut report = self.report_on(&running);
        report.failed = false;
        card.finish(report)
    }

    fn output_of(&self, running: &Running) -> String {
        let output = running.shortened(self.most_bytes);
        if output.is_empty() {
            "[It wrote nothing]".into()
        } else {
            output
        }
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
