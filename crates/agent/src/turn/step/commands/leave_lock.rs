use common::{ProcessStatus, ToolOutput};

use crate::permission::Verdict;
use crate::project::commands::Running;
use crate::turn::Host;
use crate::turn::step::Desk;
use crate::turn::step::commands::was_kept_out;
use crate::turn::step::tool_card::{Card, Yes};

const MOST_SHOWN: usize = 1200;
const MOST_LOOKED_AT: usize = 60;

const STAYS: &str = "This ran with a limit: it may only change this project. The user was asked to let it run without it and said no. Don't try to get it another way.";

pub(super) enum Leave {
    NoNeed,
    Now,
    No(String),
}

impl<H: Host> Desk<'_, H> {
    pub(super) async fn leaves_lock(
        &self,
        command: &str,
        running: &Running,
        card: &mut Card<'_, H>,
    ) -> Leave {
        let permissions = &self.tools.kit.permissions;
        if permissions.never_asks() || !was_stopped_by_the_lock(running) {
            return Leave::NoNeed;
        }
        if !permissions.project_lock.may_be_left_by(command) {
            running.stay_locked();
            return Leave::No(format!("[{STAYS}]"));
        }
        let concern = match permissions.leave_the_lock(command) {
            Verdict::Fine => return Leave::Now,
            Verdict::Never(_) => return Leave::NoNeed,
            Verdict::Ask(concern) => concern,
        };
        let wrote = running.shortened(MOST_SHOWN);
        let wrote = wrote.lines().filter(|line| !line.trim().is_empty());
        let wrote = ToolOutput::Text(wrote.map(str::to_owned).collect());
        match card.ask(concern, command.to_owned(), wrote).await {
            Ok(yes) => {
                permissions.project_lock.is_too_small_for(command);
                if yes == Yes::Always {
                    permissions.always_allow(command, false);
                }
                Leave::Now
            }
            Err(why) => {
                permissions.project_lock.has_to_do_for(command);
                running.stay_locked();
                Leave::No(match why {
                    Some(why) => format!("[{STAYS} The user said: {why}]"),
                    None => format!("[{STAYS}]"),
                })
            }
        }
    }
}

fn was_stopped_by_the_lock(running: &Running) -> bool {
    running.is_locked()
        && running.status() != ProcessStatus::Exited(0)
        && was_kept_out(&running.last_lines(MOST_LOOKED_AT).join("\n"))
}
