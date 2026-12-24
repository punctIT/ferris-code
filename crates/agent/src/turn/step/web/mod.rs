mod document;
mod site_panel;

use common::{ToolKind, ToolOutput, ToolStatus};

use crate::permission::Verdict;
use crate::tools::{MOST_FOUND, ReadWebPage, Report, SearchWeb};
use crate::turn::Host;
use crate::turn::step::tool_card::{Card, Yes};
use crate::turn::step::{Desk, Done};
use crate::web::visit;
use crate::web::{Address, Answer};

const MOST_SITES: usize = 4;
const CAN_SHOW: &str = " You can open it for the user with show_page.";

impl<H: Host> Desk<'_, H> {
    pub(super) async fn search_web(&self, wanted: &SearchWeb) -> Done {
        let words = wanted.query.trim();
        let Some(engine) = self.tools.engine.as_ref().filter(|_| !words.is_empty()) else {
            return Done::unclear("Say what to search for.");
        };
        let mut card = Card::new(ToolKind::SearchWeb, words.to_owned(), self.host);
        let permissions = &self.tools.kit.permissions;
        let verdict = permissions.search_web(engine.name());
        match card
            .agree(verdict, words.to_owned(), ToolOutput::None)
            .await
        {
            Ok(Yes::InSession | Yes::Always) => permissions.always_allow_search(engine.name()),
            Ok(Yes::ByRule | Yes::Once) => {}
            Err(done) => return done,
        }
        card.show(ToolStatus::Running);
        card.finish(match engine.find(words, MOST_FOUND).await {
            Ok(found) => wanted.report(&found, self.most_bytes),
            Err(why) => Report::failed(why),
        })
    }

    pub(super) async fn open_page(&self, wanted: &ReadWebPage) -> Done {
        let asked = match Address::read(&wanted.address) {
            Ok(address) => address,
            Err(why) => return Done::badly(why),
        };
        let mut card = Card::new(ToolKind::Web, asked.short(), self.host);
        let shelf = &self.tools.shelf;
        let known = wanted.from_line.and_then(|_| shelf.find(&asked));
        if let Some(page) = known {
            return card.finish(wanted.part_of(&page, self.most_bytes));
        }
        let permissions = &self.tools.kit.permissions;
        let mut address = asked.clone();
        for _ in 0..MOST_SITES {
            let verdict = permissions.visit(&address);
            let target = address.to_string();
            match card.agree(verdict, target, ToolOutput::None).await {
                Ok(Yes::InSession | Yes::Always) => permissions.always_allow_site(&address),
                Ok(Yes::ByRule | Yes::Once) => {}
                Err(done) => return done,
            }
            card.show(ToolStatus::Running);
            let is_allowed = |next: &Address| permissions.visit(next) == Verdict::Fine;
            match visit(&address, is_allowed).await {
                Ok(Answer::Page(page)) => {
                    let page = shelf.keep(&asked, page);
                    let mut report = wanted.part_of(&page, self.most_bytes);
                    if page.lines.is_empty() && self.tools.talks_to_the_user() {
                        report.content += CAN_SHOW;
                    }
                    return card.finish(report);
                }
                Ok(Answer::Moved(next)) => address = next,
                Err(why) => return card.finish(Report::failed(why)),
            }
        }
        card.finish(Report::failed(
            "The site keeps sending me from one address to another.",
        ))
    }
}
