use std::io;

use common::{ToolKind, ToolOutput, ToolStatus};
use sandbox::{Reach, is_ready};
use tokio::time::timeout;

use crate::project::commands::{Nature, Owner, Running, in_folder};
use crate::project::workspace::plain;
use crate::tools::{Report, RunCommand, in_one_line};
use crate::turn::Host;
use crate::turn::step::commands::follow::Wait;
use crate::turn::step::commands::needs_more::More;
use crate::turn::step::commands::{MOST_LINES, TIME_TO_STOP, output_of, report_on};
use crate::turn::step::tool_card::{Card, Yes};
use crate::turn::step::{Desk, Done, apart};

const HERE: &str = ".";

const FIRST_TIME: &str =
    "Getting the sandbox ready for this project. It takes a while only the first time.";
const WAKES: &str = "You are woken when it ends, hours later too: don't check on it. Go on with what doesn't need it. If nothing is left, end your answer in one short sentence and sleep until then.";
const SERVES: &str = "It serves at an address, so nothing wakes you when it ends.";

fn cant_start(err: &io::Error, reach: Reach) -> String {
    match reach {
        Reach::Project | Reach::Online => {
            format!("The sandbox can't be made: {err}. Run it again with needs: outside.")
        }
        Reach::Everything => format!("The command can't be started: {err}."),
    }
}

struct Held(Option<Running>);

impl Held {
    fn release(mut self) {
        self.0.take();
    }
}

impl Drop for Held {
    fn drop(&mut self) {
        if let Some(running) = &self.0 {
            running.stop();
        }
    }
}

pub(super) struct Tried {
    held: Held,
    pub running: Running,
    pub ended: Wait,
}

impl<H: Host> Desk<'_, H> {
    pub(in crate::turn::step) async fn run(&self, wanted: RunCommand) -> Done {
        let kit = &self.tools.kit;
        let command = match self.in_its_folder(&wanted) {
            Ok(command) => command,
            Err(why) => return Done::badly(why),
        };
        let mut card = Card::new(ToolKind::Command, in_one_line(&command), self.host);
        let known = kit.permissions.reach_of(&command);
        let mut reach = known.max(wanted.needs.unwrap_or(Reach::Project));
        let verdict = kit.permissions.run(&command, reach);
        match card.agree(verdict, command.clone(), ToolOutput::None).await {
            Ok(Yes::InSession | Yes::Always) => {
                kit.permissions.always_allow(&command, reach);
            }
            Ok(Yes::ByRule | Yes::Once) => {}
            Err(done) => return done,
        }
        if wanted.background.is_some() && !kit.commands.has_room() {
            let why = "Too many commands are running in the background. Stop one first.";
            return card.finish(Report::failed(why));
        }
        let mut tried = match self.try_it(&command, reach, &wanted, &mut card).await {
            Ok(tried) => tried,
            Err(why) => return card.finish(Report::failed(why)),
        };
        let mut said_no = None;
        loop {
            match self.needs_more(&command, &tried, &mut card).await {
                More::Reach(further) => reach = further,
                More::No(why) => {
                    said_no = Some(why);
                    if matches!(tried.ended, Wait::Wants(_)) {
                        card.show(ToolStatus::Running);
                        tried.ended = self.follow(&tried.running, &wanted, &mut card).await;
                    }
                    break;
                }
                More::Nothing => break,
            }
            if reach == Reach::Online && tried.running.let_online() {
                card.show(ToolStatus::Running);
                tried.ended = self.follow(&tried.running, &wanted, &mut card).await;
                continue;
            }
            tried.running.stop();
            let _ = timeout(TIME_TO_STOP, tried.running.ended()).await;
            tried = match self.try_it(&command, reach, &wanted, &mut card).await {
                Ok(tried) => tried,
                Err(why) => return card.finish(Report::failed(why)),
            };
        }
        let mut report = self.told(tried, &wanted, &command).await;
        let refused = said_no.is_some();
        if let Some(why) = said_no {
            report.content = format!("{}\n{why}", report.content);
        }
        Done {
            refused,
            ..card.finish(report)
        }
    }

    async fn try_it(
        &self,
        command: &str,
        reach: Reach,
        wanted: &RunCommand,
        card: &mut Card<'_, H>,
    ) -> Result<Tried, String> {
        let _seat = self.tools.kit.commands.seat().await;
        card.show_with(ToolStatus::Running, ToolOutput::None);
        let folder = plain(self.tools.boundary.root());
        if reach != Reach::Everything && !is_ready(&folder) {
            card.show_output(ToolOutput::Terminal(vec![FIRST_TIME.into()]));
        }
        let text = command.to_owned();
        let held = apart(move || {
            let running = Running::start(&text, &folder, reach);
            let running = running.map_err(|err| cant_start(&err, reach))?;
            Ok(Held(Some(running)))
        });
        let held = held.await?;
        let Some(running) = held.0.clone() else {
            return Err("The command can't be started.".into());
        };
        let ended = self.follow(&running, wanted, card).await;
        Ok(Tried {
            held,
            running,
            ended,
        })
    }

    async fn told(&self, tried: Tried, wanted: &RunCommand, command: &str) -> Report {
        let Tried {
            held,
            running,
            ended,
        } = tried;
        if let Some((nature, how)) = self.goes_on(&ended, &running, wanted) {
            held.release();
            let who = self.tools.mail().whose();
            let owner = Owner { who, nature };
            let commands = &self.tools.kit.commands;
            let id = commands.keep(command, running.clone(), owner);
            let wrote = output_of(&running, self.most_bytes);
            let next = match nature {
                Nature::Work => format!("\n[{WAKES}]"),
                Nature::Server if wanted.background.is_none() => format!("\n[{SERVES}]"),
                Nature::Server => String::new(),
            };
            return Report {
                content: format!(
                    "{how} in the background as process {}.\n{wrote}{next}",
                    id.0
                ),
                failed: false,
                note: Some("In the background".into()),
                pictures: Vec::new(),
                output: ToolOutput::Terminal(running.last_lines(MOST_LINES)),
            };
        }
        if ended == Wait::Ended {
            return report_on(&running, self.most_bytes);
        }
        running.stop();
        let _ = timeout(TIME_TO_STOP, running.ended()).await;
        let seconds = self.longest(wanted).as_secs();
        let how = format!("It was stopped because it didn't end in {seconds} seconds.");
        Report {
            content: format!("{how}\n{}", output_of(&running, self.most_bytes)),
            failed: true,
            note: Some(format!("Stopped after {seconds} s")),
            pictures: Vec::new(),
            output: ToolOutput::Terminal(running.last_lines(MOST_LINES)),
        }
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
