use std::io;
use std::time::Duration;

use common::{ToolKind, ToolOutput, ToolStatus};
use tokio::select;
use tokio::time::{Instant, sleep, sleep_until, timeout};

use crate::project::commands::{Nature, Owner, Reach, Running, in_folder, lock_is_ready};
use crate::project::workspace::plain;
use crate::tools::{Report, RunCommand, in_one_line};
use crate::turn::step::commands::{BETWEEN_NEWS, MOST_LINES, TIME_TO_STOP, output_of, report_on};
use crate::turn::step::tool_card::{Card, Yes};
use crate::turn::step::{Desk, Done, apart};
use crate::turn::{Attention, Host};

const HERE: &str = ".";

const FIRST_TIME: &str = "Getting this folder ready, so commands can't write outside it. It takes a while only the first time.";
const WANTED_ELSEWHERE: &str =
    "Somebody has written to you, so you don't wait for this command any more. It goes on";
const TAKES_LONG: &str = "It takes long, so it goes on";
const RUNS: &str = "It runs";
const WAKES: &str = "You are woken when it ends, hours later too: don't check on it. Go on with what doesn't need it. If nothing is left, end your answer in one short sentence and sleep until then.";
const SERVES: &str = "It serves at an address, so nothing wakes you when it ends.";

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
    Ready,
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
    pub(in crate::turn::step) async fn run(&self, wanted: RunCommand) -> Done {
        let kit = &self.tools.kit;
        let command = match self.in_its_folder(&wanted) {
            Ok(command) => command,
            Err(why) => return Done::badly(why),
        };
        let mut card = Card::new(ToolKind::Command, in_one_line(&command), self.host);
        let locked = kit.permissions.locks_commands() && !wanted.outside;
        let reach = if locked {
            Reach::Project
        } else {
            Reach::Everything
        };
        let verdict = kit.permissions.run(&command, locked);
        match card.agree(verdict, command.clone(), ToolOutput::None).await {
            Ok(Yes::InSession | Yes::Always) => {
                kit.permissions.always_allow(&command, locked);
            }
            Ok(Yes::ByRule | Yes::Once) => {}
            Err(done) => return done,
        }
        if wanted.background.is_some() && !kit.commands.has_room() {
            let why = "Too many commands are running in the background. Stop one first.";
            return card.finish(Report::failed(why));
        }
        let _seat = kit.commands.seat().await;
        card.show(ToolStatus::Running);
        let folder = plain(self.tools.boundary.root());
        if locked && !lock_is_ready(&folder) {
            card.show_output(ToolOutput::Terminal(vec![FIRST_TIME.into()]));
        }
        let text = command.clone();
        let started = apart(move || {
            let running = Running::start(&text, &folder, reach);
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
        let ended = self.follow(&running, &wanted, &mut card).await;
        if let Some((nature, how)) = self.goes_on(ended, &running, &wanted) {
            held.release();
            let who = self.tools.mail().whose();
            let owner = Owner { who, nature };
            let id = kit.commands.keep(&command, running.clone(), owner);
            let wrote = output_of(&running, self.most_bytes);
            let next = match nature {
                Nature::Work => format!("\n[{WAKES}]"),
                Nature::Server if wanted.background.is_none() => format!("\n[{SERVES}]"),
                Nature::Server => String::new(),
            };
            return card.finish(Report {
                content: format!(
                    "{how} in the background as process {}.\n{wrote}{next}",
                    id.0
                ),
                failed: false,
                note: Some("In the background".into()),
                pictures: Vec::new(),
                output: ToolOutput::Terminal(running.last_lines(MOST_LINES)),
            });
        }
        if ended == Wait::Ended {
            return card.finish(report_on(&running, self.most_bytes));
        }
        running.stop();
        let _ = timeout(TIME_TO_STOP, running.ended()).await;
        let seconds = self.longest(&wanted).as_secs();
        let how = format!("It was stopped because it didn't end in {seconds} seconds.");
        card.finish(Report {
            content: format!("{how}\n{}", output_of(&running, self.most_bytes)),
            failed: true,
            note: Some(format!("Stopped after {seconds} s")),
            pictures: Vec::new(),
            output: ToolOutput::Terminal(running.last_lines(MOST_LINES)),
        })
    }

    fn longest(&self, wanted: &RunCommand) -> Duration {
        match wanted.background {
            Some(_) => wanted.first_look(),
            None => wanted.limit().unwrap_or(self.tools.kit.commands.patience()),
        }
    }

    fn goes_on(
        &self,
        ended: Wait,
        running: &Running,
        wanted: &RunCommand,
    ) -> Option<(Nature, &'static str)> {
        let may_stay = self.tools.kit.commands.has_room();
        let declared = wanted.background;
        match ended {
            Wait::Interrupted if may_stay => {
                Some((declared.unwrap_or(Nature::Work), WANTED_ELSEWHERE))
            }
            Wait::Ready => Some((Nature::Server, RUNS)),
            Wait::TooLong if declared.is_some() => declared.map(|nature| (nature, RUNS)),
            Wait::TooLong if may_stay && wanted.limit().is_none() => {
                let nature = if running.names_an_address() {
                    Nature::Server
                } else {
                    Nature::Work
                };
                Some((nature, TAKES_LONG))
            }
            _ => None,
        }
    }

    async fn follow(&self, running: &Running, wanted: &RunCommand, card: &mut Card<'_, H>) -> Wait {
        let commands = &self.tools.kit.commands;
        let begun = Instant::now();
        let (end, rests) = (begun + self.longest(wanted), begun + commands.patience());
        let serves = wanted.background == Some(Nature::Server);
        let mut news = running.news();
        while running.status().is_running() {
            card.show_output(ToolOutput::Terminal(running.last_lines(MOST_LINES)));
            if serves && running.names_an_address() {
                sleep(BETWEEN_NEWS).await;
                if running.status().is_running() {
                    return Wait::Ready;
                }
                continue;
            }
            let may_leave = commands.has_room();
            let only_waits = Instant::now() >= rests;
            let attention = if only_waits {
                Attention::Free
            } else {
                Attention::Busy
            };
            select! {
                biased;
                () = sleep_until(end) => return Wait::TooLong,
                () = self.host.called(attention), if may_leave => return Wait::Interrupted,
                () = self.tools.mail().called(), if may_leave && only_waits => {
                    return Wait::Interrupted;
                }
                () = sleep_until(rests), if !only_waits => {}
                _ = news.changed() => {}
            }
            if running.status().is_running() {
                sleep(BETWEEN_NEWS).await;
            }
            news.mark_unchanged();
        }
        Wait::Ended
    }

    fn in_its_folder(&self, wanted: &RunCommand) -> Result<String, String> {
        let boundary = &self.tools.boundary;
        let asked = wanted.folder.as_deref().unwrap_or_default();
        let place = boundary.locate(asked).map_err(|why| format!("{why}."))?;
        if !place.path.is_dir() {
            return Err(format!("There is no folder {asked}."));
        }
        let folder = boundary.show(&place.path);
        Ok(match folder.as_str() {
            HERE => wanted.command.clone(),
            folder => in_folder(folder, &wanted.command),
        })
    }
}
