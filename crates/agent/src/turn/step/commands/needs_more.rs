use common::{ProcessStatus, ToolOutput};

use crate::permission::Verdict;
use crate::project::commands::{
    LOCK_LIMITS, LOCK_SIGNS, Reach, Running, SIGNS_OF_NO_INTERNET, Wish,
};
use crate::turn::Host;
use crate::turn::step::Desk;
use crate::turn::step::commands::follow::Wait;
use crate::turn::step::commands::run::Tried;
use crate::turn::step::tool_card::{Card, Yes};

const MOST_SHOWN: usize = 1200;
const MOST_LOOKED_AT: usize = 60;

const STAYS: &str = "This ran in a sandbox. The user was asked to give it more";
const DONT_TRY: &str = "and said no. Don't try to get it another way.";

pub(super) enum More {
    Nothing,
    Reach(Reach),
    No(String),
}

impl<H: Host> Desk<'_, H> {
    pub(super) async fn needs_more(
        &self,
        command: &str,
        tried: &Tried,
        card: &mut Card<'_, H>,
    ) -> More {
        let running = &tried.running;
        let wish = match &tried.ended {
            Wait::Interrupted => return More::Nothing,
            Wait::Wants(wish) => wish.clone(),
            Wait::Ended | Wait::Ready | Wait::TooLong => match wish_after(running) {
                Some(wish) => wish,
                None => return More::Nothing,
            },
        };
        let permissions = &self.tools.kit.permissions;
        if permissions.never_asks() && wish.needs == Reach::Everything {
            if !matches!(tried.ended, Wait::Wants(_)) {
                return More::Nothing;
            }
            running.stop();
            return More::No(format!("[{}.]\n{LOCK_LIMITS}", wish.tried));
        }
        let lock = &permissions.project_lock;
        if lock.was_refused_to(command, wish.needs) {
            running.stay_locked();
            return More::No(format!("[{STAYS} {DONT_TRY}]"));
        }
        let concern = match permissions.reach_further(command, wish.needs) {
            Verdict::Fine => return More::Reach(wish.needs),
            Verdict::Never(_) => return More::Nothing,
            Verdict::Ask(concern) => concern,
        };
        let wrote = running.shortened(MOST_SHOWN);
        let wrote = wrote.lines().filter(|line| !line.trim().is_empty());
        let tried = Some(wish.tried).filter(|tried| !tried.is_empty());
        let shown = tried.into_iter().chain(wrote.map(str::to_owned));
        let shown = ToolOutput::Text(shown.collect());
        match card.ask(concern, command.to_owned(), shown).await {
            Ok(yes) => {
                lock.is_needed_by(command, wish.needs);
                if yes == Yes::Always {
                    permissions.always_allow(command, wish.needs);
                }
                More::Reach(wish.needs)
            }
            Err(why) => {
                lock.is_refused_to(command, wish.needs);
                running.stay_locked();
                More::No(match why {
                    Some(why) => format!("[{STAYS} {DONT_TRY} The user said: {why}]"),
                    None => format!("[{STAYS} {DONT_TRY}]"),
                })
            }
        }
    }
}

fn wish_after(running: &Running) -> Option<Wish> {
    let went_well = running.status() == ProcessStatus::Exited(0);
    if !running.may_leave_the_lock() || went_well {
        return None;
    }
    let output = running.last_lines(MOST_LOOKED_AT).join("\n");
    needed_by(&output, running).map(|needs| Wish {
        needs,
        tried: String::new(),
    })
}

pub(super) fn was_kept_out(output: &str, running: &Running) -> bool {
    needed_by(output, running).is_some()
}

fn needed_by(output: &str, running: &Running) -> Option<Reach> {
    let lower = output.to_lowercase();
    let has = |signs: &[&str]| signs.iter().any(|sign| lower.contains(sign));
    if running.reach() == Reach::Project && has(&SIGNS_OF_NO_INTERNET) {
        return Some(Reach::Online);
    }
    let is_stopped = has(&LOCK_SIGNS) || running.misses_what_the_lock_hides(output);
    is_stopped.then_some(Reach::Everything)
}
