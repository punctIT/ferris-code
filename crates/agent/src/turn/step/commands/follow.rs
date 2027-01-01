use std::pin::pin;
use std::time::Duration;

use common::ToolOutput;
use sandbox::Wish;
use tokio::select;
use tokio::time::{Instant, sleep, sleep_until};

use crate::project::commands::{Nature, Running};
use crate::tools::RunCommand;
use crate::turn::step::Desk;
use crate::turn::step::commands::{BETWEEN_NEWS, MOST_LINES};
use crate::turn::step::tool_card::Card;
use crate::turn::{Attention, Host};

const TIME_TO_FAIL_IN_THE_SANDBOX: Duration = Duration::from_secs(2);

const WANTED_ELSEWHERE: &str =
    "Somebody has written to you, so you don't wait for this command any more. It goes on";
const TAKES_LONG: &str = "It takes long, so it goes on";
const RUNS: &str = "It runs";

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Wait {
    Ended,
    Wants(Wish),
    Ready,
    TooLong,
    Interrupted,
}

impl<H: Host> Desk<'_, H> {
    pub(super) fn longest(&self, wanted: &RunCommand) -> Duration {
        match wanted.background {
            Some(_) => wanted.first_look(),
            None => wanted.limit().unwrap_or(self.tools.kit.commands.patience()),
        }
    }

    pub(super) fn goes_on(
        &self,
        ended: &Wait,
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

    pub(super) async fn follow(
        &self,
        running: &Running,
        wanted: &RunCommand,
        card: &mut Card<'_, H>,
    ) -> Wait {
        let commands = &self.tools.kit.commands;
        let begun = Instant::now();
        let (end, rests) = (begun + self.longest(wanted), begun + commands.patience());
        let serves = wanted.background == Some(Nature::Server);
        let settles = if running.is_in_sandbox() {
            TIME_TO_FAIL_IN_THE_SANDBOX
        } else {
            BETWEEN_NEWS
        };
        let mut news = running.news();
        let mut wishes = pin!(running.wishes());
        while running.status().is_running() {
            card.show_output(ToolOutput::Terminal(running.last_lines(MOST_LINES)));
            if serves && running.names_an_address() {
                sleep(settles).await;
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
                wish = &mut wishes, if running.may_leave_the_sandbox() => return Wait::Wants(wish),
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
}
