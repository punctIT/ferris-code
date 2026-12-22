use common::{Concern, PermissionMode, ToolOutput, ToolStatus};

use crate::permission::{Reach, Verdict};
use crate::tools::{Change, Report};
use crate::turn::Host;
use crate::turn::step::card::{Card, Yes};
use crate::turn::step::{Desk, Done, apart};

impl<H: Host> Desk<'_, H> {
    pub(super) async fn change(&self, change: Change) -> Done {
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
            match apart(move || change.prepare(&path, &name, &kit)).await {
                Ok(ready) => prepared = Some(ready),
                Err(why) => return card.finish(Report::failed(why)),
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
        card.finish(report.await.unwrap_or_else(Report::failed))
    }
}
