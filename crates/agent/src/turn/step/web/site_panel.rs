use std::fs;
use std::path::PathBuf;
use std::time::Duration;

use common::{
    PageAct, PageDeed, PageItem, PageScroll, PageSeen, PageWish, ToolKind, ToolOutput, ToolStatus,
};
use tokio::time::timeout;

use crate::tools::web::see_page;
use crate::tools::{Kit, Report, SeePage, ShowPage, clip};
use crate::turn::Host;
use crate::turn::step::tool_card::{Card, Yes};
use crate::turn::step::{Desk, Done, apart};
use crate::web::{Address, Page, Panel};

const LONGEST_LOOK: Duration = Duration::from_secs(60);
const SHOWN: &str = "The user has the page open in the panel next to the conversation. see_page shows you what is on it.";
const NO_ANSWER: &str = "The panel with the page doesn't answer.";
const LOOK_FIRST: &str = "Look at the page with see_page first.";
const SECRET: &str = "Only the user types passwords, card numbers and codes. Ask them to fill it in there, then go on.";
const LONGEST_NAME: usize = 80;
const NO_PICTURE: &str = "it couldn't be taken.";

struct Photo(Option<PathBuf>);

impl Photo {
    fn of(seen: &PageSeen) -> Self {
        Self(seen.picture.as_ref().map(PathBuf::from))
    }
}

impl Drop for Photo {
    fn drop(&mut self) {
        if let Some(path) = &self.0 {
            let _ = fs::remove_file(path);
        }
    }
}

impl<H: Host> Desk<'_, H> {
    pub(in crate::turn::step) async fn show_page(&self, wanted: &ShowPage) -> Done {
        if let Some(place) = self.document(&wanted.address) {
            return self.show_document(place).await;
        }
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
        let done = card.finish(Report {
            content: SHOWN.into(),
            failed: false,
            note: None,
            pictures: Vec::new(),
            output: ToolOutput::None,
        });
        if wanted.look.unwrap_or_default() {
            return self.see_page(&SeePage::default()).await;
        }
        done
    }

    fn wish(&self, picture: bool, act: Option<PageAct>) -> PageWish {
        PageWish {
            most_bytes: see_page::share_of(self.most_bytes),
            picture,
            act,
        }
    }

    async fn glance(&self, wish: PageWish) -> Result<(Page, PageSeen, Photo), String> {
        let seen = timeout(LONGEST_LOOK, self.host.page(wish)).await;
        let seen = seen.map_err(|_| NO_ANSWER)??;
        let photo = Photo::of(&seen);
        Ok((Page::seen(&seen)?, seen, photo))
    }

    pub(in crate::turn::step) async fn see_page(&self, wanted: &SeePage) -> Done {
        let picture = wanted.picture.unwrap_or_default();
        match self.glance(self.wish(picture, None)).await {
            Ok((page, seen, photo)) => {
                let photo = picture.then_some(photo);
                self.tell(&page, &seen, photo).await
            }
            Err(why) => {
                let card = Card::new(ToolKind::See, "the page in the panel".into(), self.host);
                card.finish(Report::failed(why))
            }
        }
    }

    async fn tell(&self, page: &Page, seen: &PageSeen, photo: Option<Photo>) -> Done {
        let mut card = Card::new(ToolKind::See, page.address.to_string(), self.host);
        let kit = &self.tools.kit;
        let verdict = kit.permissions.see(&page.address);
        let answer = card.agree(verdict, page.address.to_string(), ToolOutput::None);
        match answer.await {
            Ok(Yes::InSession | Yes::Always) => kit.permissions.allow_seeing(&page.address),
            Ok(Yes::ByRule | Yes::Once) => {}
            Err(done) => return done,
        }
        let picture = match photo {
            Some(photo) => {
                let album = kit.album.clone();
                let kept = apart(move || {
                    let path = photo.0.as_ref().ok_or(NO_PICTURE)?;
                    album.keep_file(path)
                });
                Some(kept.await)
            }
            None => None,
        };
        kit.panel.saw(&page.address, &seen.items);
        card.finish(see_page::report(page, seen, picture))
    }

    pub(in crate::turn::step) async fn use_page(&self, deed: PageDeed) -> Done {
        let Kit {
            permissions, panel, ..
        } = &self.tools.kit;
        let Some(address) = panel.address() else {
            return Done::badly(LOOK_FIRST);
        };
        let target = match described(&deed, panel) {
            Ok(what) => format!("{what} on {}", address.site()),
            Err(why) => return Done::badly(why),
        };
        let mut card = Card::new(ToolKind::Use, target.clone(), self.host);
        let only_scrolls = matches!(deed, PageDeed::Scroll(_));
        let verdict = if only_scrolls {
            permissions.see(&address)
        } else {
            permissions.use_page(&address)
        };
        match card.agree(verdict, target, ToolOutput::None).await {
            Ok(Yes::InSession | Yes::Always) => {
                permissions.allow_seeing(&address);
                if !only_scrolls {
                    permissions.allow_using(&address);
                }
            }
            Ok(Yes::ByRule | Yes::Once) => {}
            Err(done) => return done,
        }
        card.show(ToolStatus::Running);
        let act = PageAct {
            site: address.site(),
            deed,
        };
        let (page, seen, _) = match self.glance(self.wish(false, Some(act))).await {
            Ok(looked) => looked,
            Err(why) => return card.finish(Report::failed(why)),
        };
        if page.address.site() == address.site() {
            panel.saw(&page.address, &seen.items);
            return card.finish(see_page::report(&page, &seen, None));
        }
        card.show(ToolStatus::Passed);
        self.tell(&page, &seen, None).await
    }
}

fn described(deed: &PageDeed, panel: &Panel) -> Result<String, String> {
    let item = |on: u32| {
        let item = panel.item(on);
        item.ok_or_else(|| format!("There is no [{on}] in your newest look at the page."))
    };
    let named = |item: &PageItem| match item.name.as_str() {
        "" => "something without a name".to_owned(),
        name => format!("“{}”", clip(name, LONGEST_NAME)),
    };
    Ok(match deed {
        PageDeed::Press(on) => format!("Press {}", named(&item(*on)?)),
        PageDeed::Type { on, text, .. } => {
            let item = item(*on)?;
            if item.is_secret {
                return Err(SECRET.into());
            }
            match text {
                Some(text) => format!("Write “{text}” in {}", named(&item)),
                None => format!("Press Enter in {}", named(&item)),
            }
        }
        PageDeed::Scroll(PageScroll::Up) => "Scroll up".into(),
        PageDeed::Scroll(PageScroll::Down) => "Scroll down".into(),
    })
}
