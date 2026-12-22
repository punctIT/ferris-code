use std::time::Duration;

use common::{ProcessStatus, ToolKind, ToolOutput, ToolStatus};
use tokio::time::{Instant, sleep, timeout, timeout_at};

use crate::commands::Running;
use crate::tools::{CheckCommand, Report, RunCommand, in_one_line};
use crate::turn::Host;
use crate::turn::step::card::{Card, Yes};
use crate::turn::step::{Desk, Done, apart};
use crate::workspace::plain;

const MOST_LINES: usize = 200;
const BETWEEN_NEWS: Duration = Duration::from_millis(200);
const FIRST_LOOK: Duration = Duration::from_secs(2);
const TIME_TO_STOP: Duration = Duration::from_secs(5);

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
        let verdict = kit.permissions.run(&wanted.command);
        let command = wanted.command.clone();
        match card.agree(verdict, command.clone(), ToolOutput::None).await {
            Ok(Yes::InSession | Yes::Always) => kit.permissions.always_allow(&command),
            Ok(Yes::ByRule | Yes::Once) => {}
            Err(done) => return done,
        }
        if wanted.background && !kit.commands.has_room() {
            let why = "Too many commands are running in the background. Stop one first.";
            return card.finish(Report::failed(why));
        }
        card.show(ToolStatus::Running);
        let folder = plain(self.tools.boundary.root());
        let started = apart(move || {
            let running = Running::start(&command, &folder);
            let running = running.map_err(|err| format!("The command can't be started: {err}."))?;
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
        let in_time = follow(&running, longest, &mut card).await;
        if !in_time && wanted.background {
            held.release();
            let id = kit.commands.keep(&wanted.command, running.clone());
            let wrote = self.output_of(&running);
            return card.finish(Report {
                content: format!("It runs in the background as process {}.\n{wrote}", id.0),
                failed: false,
                note: Some("In the background".into()),
                output: ToolOutput::Terminal(running.last_lines(MOST_LINES)),
            });
        }
        if in_time {
            return card.finish(self.report_on(&running));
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
            output: ToolOutput::Terminal(running.last_lines(MOST_LINES)),
        }
    }
}

async fn follow<H: Host>(running: &Running, longest: Duration, card: &mut Card<'_, H>) -> bool {
    let end = Instant::now() + longest;
    let mut news = running.news();
    while running.status().is_running() {
        card.show_output(ToolOutput::Terminal(running.last_lines(MOST_LINES)));
        let late = Instant::now() >= end;
        if late || timeout_at(end, news.changed()).await.is_err() {
            return false;
        }
        if running.status().is_running() {
            sleep(BETWEEN_NEWS).await;
        }
        news.mark_unchanged();
    }
    true
}
