use tokio::select;

use crate::project::commands::Commands;
use crate::provider::ChatMessage;
use crate::subagent::Mailbox;
use crate::turn::agent_loop::Lead;
use crate::turn::agent_loop::repetition_guard::Guard;
use crate::turn::step::tell_the_end;
use crate::turn::{Attention, Host, Progress};

const GO_ON: &str = "[Go on with what waited for this.]";

impl<'a, H: Host> Lead<'a, H> {
    fn commands(&self) -> Option<(&'a Commands, &'a Mailbox)> {
        let tools = self.task.tools.as_ref().filter(|_| !self.task.is_aside)?;
        Some((&tools.kit.commands, tools.mail()))
    }

    pub(super) fn awaits_a_command(&self) -> bool {
        let awaited = |(commands, mail): (&Commands, &Mailbox)| commands.is_awaited(mail.whose());
        self.commands().is_some_and(awaited)
    }

    pub(super) async fn wait_for_news(&mut self) -> bool {
        while self.team.is_out() || self.team.settles() || self.awaits_a_command() {
            self.sleep().await;
            if self.hear().await {
                return true;
            }
        }
        false
    }

    async fn sleep(&mut self) {
        let awaited = self.commands().filter(|_| self.awaits_a_command());
        let Some((commands, mail)) = awaited else {
            return self.team.wait().await;
        };
        let team_is_out = self.team.is_out();
        if !team_is_out {
            self.host.report(Progress::Asleep);
        }
        select! {
            biased;
            () = self.team.wait(), if team_is_out => {}
            () = commands.one_ends(mail.whose()) => {}
            () = self.host.called(Attention::Free) => {}
            () = mail.called() => {}
        }
    }

    pub(super) fn read_ended(&mut self) -> bool {
        let Some((commands, mail)) = self.commands() else {
            return false;
        };
        let ended = commands.ended(mail.whose());
        if ended.is_empty() {
            return false;
        }
        let budget = self.task.model.budget;
        let ended = ended.iter();
        let told = ended.map(|ended| tell_the_end(ended, budget, self.host));
        let told: Vec<String> = told.chain([GO_ON.to_owned()]).collect();
        self.note(ChatMessage::report(told.join("\n\n")));
        self.guard = Guard::default();
        true
    }
}
