use common::ToolOutput;

use crate::permission::Reach;
use crate::tools::{Look, Report, Scene, Wanted};
use crate::turn::Host;
use crate::turn::step::card::{Card, Yes};
use crate::turn::step::{Desk, Done, apart};

impl<H: Host> Desk<'_, H> {
    pub(super) async fn look(&self, look: Look) -> Done {
        let boundary = self.tools.boundary.clone();
        let place = match boundary.locate(look.path()) {
            Ok(place) => place,
            Err(why) => return Done::badly(format!("{why}.")),
        };
        let permissions = &self.tools.kit.permissions;
        let shown = boundary.show(&place.path);
        let mut card = Card::new(look.kind(), look.target(&shown), self.host);
        let verdict = permissions.read(&place);
        match card.agree(verdict, shown, ToolOutput::None).await {
            Ok(Yes::InSession | Yes::Always) => permissions.grants.add(&place.path, Reach::Read),
            Ok(Yes::ByRule | Yes::Once) => {}
            Err(done) => return done,
        }
        card.show(common::ToolStatus::Running);
        let (_held, wanted) = Wanted::new();
        let (seen, most_bytes) = (self.tools.kit.seen.clone(), self.most_bytes);
        let report = apart(move || {
            Ok(look.run(&Scene {
                boundary: &boundary,
                path: &place.path,
                seen: &seen,
                most_bytes,
                wanted,
            }))
        });
        card.finish(report.await.unwrap_or_else(Report::failed))
    }
}
