use common::{Concern, PermissionMode, ToolOutput, ToolStatus};

use crate::permission::{Reach, Verdict};
use crate::subagent::describes_an_agent;
use crate::tools::{Change, Refusal, Report};
use crate::turn::Host;
use crate::turn::step::tool_card::{Card, Yes};
use crate::turn::step::{Desk, Done, apart};

const STARTS_NOTHING: &str = "\nThis only describes a kind of agent for later. It starts nothing: to have agents at work now, use spawn_agent or share_tasks.";

impl<H: Host> Desk<'_, H> {
    pub(in crate::turn::step) async fn change(&self, change: Change) -> Done {
        let boundary = &self.tools.boundary;
        let place = match boundary.locate(change.path()) {
            Ok(place) => place,
            Err(why) => return Done::badly(format!("{why}.")),
        };
        let (kit, turn) = (self.tools.kit.clone(), self.tools.turn());
        let permissions = &self.tools.kit.permissions;
        let shown = boundary.show(&place.path);
        let mut card = Card::new(change.kind(), shown.clone(), self.host);
        let verdict = permissions.change(&place);
        let mut prepared = None;
        if !matches!(verdict, Verdict::Never(_)) {
            let (kit, path, name) = (kit.clone(), place.path.clone(), shown.clone());
            let may_show = permissions.read(&place) == Verdict::Fine;
            let most_shown = if may_show { self.most_bytes } else { 0 };
            let ready = apart(move || Ok(change.prepare(&path, &name, &kit, most_shown)));
            match ready.await.map_err(Refusal::from).flatten() {
                Ok(ready) => prepared = Some(ready),
                Err(refusal) => return card.finish(refusal.into()),
            }
        }
        let preview = prepared.as_ref().map_or(ToolOutput::None, |prepared| {
            ToolOutput::Diff(prepared.diff.clone())
        });
        match card.agree(verdict, shown, preview).await {
            Ok(Yes::InSession | Yes::Always) => {
                if verdict == Verdict::Ask(Concern::ChangesFiles) {
                    permissions.set_mode(PermissionMode::AutoAcceptEdits);
                } else {
                    permissions.grants.add(&place.path, Reach::Change);
                }
            }
            Ok(Yes::ByRule | Yes::Once) => {}
            Err(done) => return done,
        }
        card.show(ToolStatus::Running);
        let report = apart(move || {
            let prepared = prepared.ok_or("There is nothing to write.")?;
            Ok(prepared.apply(turn, &kit))
        });
        let mut done = card.finish(report.await.unwrap_or_else(Report::failed));
        if !done.failed && self.tools.crew().is_some() && describes_an_agent(&place.path) {
            done.content += STARTS_NOTHING;
        }
        done
    }
}
