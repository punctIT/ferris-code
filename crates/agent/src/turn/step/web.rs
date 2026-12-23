use common::{ToolKind, ToolOutput, ToolStatus};

use crate::permission::Verdict;
use crate::tools::{ReadWebPage, Report, ShowPage};
use crate::turn::Host;
use crate::turn::step::card::{Card, Yes};
use crate::turn::step::{Desk, Done};
use crate::web::{Address, Answer, visit};

const MOST_SITES: usize = 4;
const SHOWN: &str = "The user has the page open in the panel next to the conversation. You don't see what is on it.";
const CAN_SHOW: &str = " You can open it for the user with show_page.";

impl<H: Host> Desk<'_, H> {
    pub(super) async fn show_page(&self, wanted: &ShowPage) -> Done {
        let address = match Address::read(&wanted.address) {
            Ok(address) => address,
            Err(why) => return Done::badly(why),
        };
        let mut card = Card::new(ToolKind::Show, address.to_string(), self.host);
        let permissions = &self.tools.kit.permissions;
        let verdict = permissions.visit(&address);
        let answer = card.agree(verdict, address.to_string(), ToolOutput::None);
        match answer.await {
            Ok(Yes::InSession | Yes::Always) => permissions.always_allow_site(&address),
            Ok(Yes::ByRule | Yes::Once) => {}
            Err(done) => return done,
        }
        card.finish(Report {
            content: SHOWN.into(),
            failed: false,
            note: None,
            output: ToolOutput::None,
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
