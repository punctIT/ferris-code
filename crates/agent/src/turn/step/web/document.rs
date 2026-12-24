use common::{FileKind, ToolKind, ToolOutput};

use crate::permission::Reach;
use crate::project::workspace::Place;
use crate::tools::Report;
use crate::turn::Host;
use crate::turn::step::tool_card::{Card, Yes};
use crate::turn::step::{Desk, Done};

const SHOWN: &str = "The user has the file open in the panel next to the conversation.";

impl<H: Host> Desk<'_, H> {
    pub(super) fn document(&self, named: &str) -> Option<Place> {
        let named = named.trim();
        if named.contains("://") {
            return None;
        }
        let on_a_network = named.starts_with(r"\\") || named.starts_with("//");
        let place = self.tools.boundary.locate(named).ok()?;
        let first = named.split(['/', '\\']).next().unwrap_or(named);
        let could_be_a_site = first != named && first.contains('.') && !first.starts_with('.');
        let is_named_like_one = FileKind::of(named) != FileKind::Text && !could_be_a_site;
        let is_there = || !on_a_network && place.path.is_file();
        (on_a_network || is_named_like_one || is_there()).then_some(place)
    }

    pub(super) async fn show_document(&self, place: Place) -> Done {
        let shown = self.tools.boundary.show(&place.path);
        let mut card = Card::new(ToolKind::Show, shown.clone(), self.host);
        let permissions = &self.tools.kit.permissions;
        let verdict = permissions.read(&place);
        match card.agree(verdict, shown, ToolOutput::None).await {
            Ok(Yes::InSession | Yes::Always) => permissions.grants.add(&place.path, Reach::Read),
            Ok(Yes::ByRule | Yes::Once) => {}
            Err(done) => return done,
        }
        if !place.path.is_file() {
            return card.finish(Report::failed("This file doesn't exist."));
        }
        card.finish(Report {
            content: SHOWN.into(),
            failed: false,
            note: None,
            pictures: Vec::new(),
            output: ToolOutput::None,
        })
    }
}
