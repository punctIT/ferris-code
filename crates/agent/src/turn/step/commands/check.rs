use std::time::Duration;

use common::{ToolKind, ToolStatus};
use tokio::select;
use tokio::time::{sleep, timeout};

use crate::project::commands::Running;
use crate::tools::{CheckCommand, in_one_line};
use crate::turn::step::commands::{BETWEEN_NEWS, TIME_TO_STOP};
use crate::turn::step::tool_card::Card;
use crate::turn::step::{Desk, Done};
use crate::turn::{Attention, Host};

const WORTH_A_LOOK: Duration = Duration::from_secs(10);

impl<H: Host> Desk<'_, H> {
    pub(in crate::turn::step) async fn check(&self, wanted: &CheckCommand) -> Done {
        let found = self.tools.kit.commands.find(wanted.process());
        let Some((command, running)) = found else {
            let id = wanted.process().0;
            return Done::badly(format!("There is no process {id}."));
        };
        let mut card = Card::new(ToolKind::Check, in_one_line(&command), self.host);
        card.show(ToolStatus::Running);
        if wanted.all {
            running.tell_again();
        }
        if wanted.stop {
            running.stop();
            let _ = timeout(TIME_TO_STOP, running.ended()).await;
        } else {
            select! {
                () = until_worth_a_look(&running, wanted.wait()) => {}
                () = self.host.called(Attention::Busy) => {}
            }
        }
        let mut report = self.report_on(&running);
        report.failed = false;
        card.finish(report)
    }
}

async fn until_worth_a_look(running: &Running, wait: Duration) {
    let mut news = running.news();
    let ready = async {
        while running.status().is_running() && !running.names_an_address() {
            let _ = news.changed().await;
        }
    };
    let _ = timeout(wait, ready).await;
    let mut news = running.news();
    if running.status().is_running() && !running.has_unheard() {
        let _ = timeout(WORTH_A_LOOK, news.changed()).await;
        sleep(BETWEEN_NEWS).await;
    }
}
