use std::time::Duration;

use common::{ToolKind, ToolStatus};
use tokio::select;
use tokio::time::{sleep, timeout};

use crate::project::commands::{Look, Nature, Running};
use crate::tools::{CheckCommand, in_one_line};
use crate::turn::step::commands::{BETWEEN_NEWS, TIME_TO_STOP, report_on};
use crate::turn::step::tool_card::Card;
use crate::turn::step::{Desk, Done};
use crate::turn::{Attention, Host};

const WORTH_A_LOOK: Duration = Duration::from_secs(10);
const LOOKS_IN_A_ROW: [Duration; 4] = [
    Duration::ZERO,
    Duration::from_secs(60),
    Duration::from_secs(4 * 60),
    Duration::from_secs(15 * 60),
];

const YOU_ARE_WOKEN: &str = "[Don't look again: you are woken when it ends. If nothing else is left, end your answer in one short sentence and sleep until then.]";

impl<H: Host> Desk<'_, H> {
    pub(in crate::turn::step) async fn check(&self, wanted: &CheckCommand) -> Done {
        let commands = &self.tools.kit.commands;
        let id = wanted.process();
        let Some(look) = commands.look(id) else {
            return Done::badly(format!("There is no process {}.", id.0));
        };
        let running = &look.running;
        let mut card = Card::new(ToolKind::Check, in_one_line(&look.command), self.host);
        card.show(ToolStatus::Running);
        if wanted.all {
            running.tell_again();
        }
        if wanted.stop {
            running.stop();
            let _ = timeout(TIME_TO_STOP, running.ended()).await;
        } else {
            self.wait_a_little(&look).await;
        }
        let mut report = report_on(running, self.most_bytes);
        report.failed = false;
        if look.nature == Nature::Work && running.status().is_running() {
            report.content = format!("{}\n{YOU_ARE_WOKEN}", report.content);
        }
        commands.told(id, self.tools.mail().whose());
        card.finish(report)
    }

    async fn wait_a_little(&self, look: &Look) {
        let looks = (look.in_a_row as usize).min(LOOKS_IN_A_ROW.len() - 1);
        let wait = match look.nature {
            Nature::Work => LOOKS_IN_A_ROW[looks],
            Nature::Server => Duration::ZERO,
        };
        let only_waits = !wait.is_zero();
        let attention = if only_waits {
            Attention::Free
        } else {
            Attention::Busy
        };
        select! {
            () = until_worth_a_look(&look.running, wait) => {}
            () = self.host.called(attention) => {}
            () = self.tools.mail().called(), if only_waits => {}
        }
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
