use common::{AskAbout, AskReply, ToolKind, ToolOutput, ToolStatus};

use crate::tools::plan_title;
use crate::turn::Host;
use crate::turn::step::tool_card::Card;
use crate::turn::step::{Desk, Done};

const NOTHING_TO_APPROVE: &str =
    "The user already lets you work, so there is nothing to approve. Go on with the work.";
const APPROVED: &str = "The user approved the plan. You can change files and run commands now. Keep the steps with update_tasks and start with the first one.";
const NOW_THE_AGENTS: &str = " The agents of the plan start now, with spawn_agent or share_tasks: those that looked something up for the plan can't change anything.";
const NOT_YET: &str = "The user doesn't want to start with this plan. Don't propose it again: ask in one sentence what should be different, then stop.";

impl<H: Host> Desk<'_, H> {
    pub(in crate::turn::step) async fn propose(&self, plan: String) -> Done {
        let permissions = &self.tools.kit.permissions;
        if !permissions.only_plans() {
            return Done::badly(NOTHING_TO_APPROVE);
        }
        let mut card = Card::new(ToolKind::Plan, plan_title(&plan).to_owned(), self.host);
        card.show_with(ToolStatus::Waiting, ToolOutput::Markdown(plan));
        let about = AskAbout::Plan;
        let reply = self.host.ask(about.clone()).await;
        if let Some(mode) = about.mode_after(&reply) {
            permissions.set_mode(mode);
            card.show(ToolStatus::Passed);
            let agents = match self.tools.mail().expects_a_team() {
                true => NOW_THE_AGENTS,
                false => "",
            };
            return Done::well(format!("{APPROVED}{agents}"));
        }
        card.show(ToolStatus::Denied);
        let why = match reply {
            AskReply::Deny { why } => why,
            AskReply::Answer(why) => Some(why),
            AskReply::AllowOnce | AskReply::AllowInSession | AskReply::AllowAlways => None,
        };
        let why = why.map(|why| why.trim().to_owned());
        Done::badly(match why.filter(|why| !why.is_empty()) {
            Some(why) => {
                format!(
                    "The user wants another plan and said: {why}\nChange it and propose it again."
                )
            }
            None => NOT_YET.into(),
        })
    }
}
