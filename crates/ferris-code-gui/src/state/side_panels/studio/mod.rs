pub mod design;
mod markup;
pub mod stage;
mod style;

use common::DesignInfo;

use crate::platform::web::Trouble;
use crate::state::side_panels::studio::design::Design;
use crate::state::side_panels::studio::stage::{
    At, Heard, Order, Said, Screen, Spot, Told, Tool, Zoom,
};

struct Page {
    path: String,
    place: Option<At>,
    is_a_guest: bool,
    design: Design,
}

impl Page {
    fn new(path: &str) -> Self {
        Self {
            path: path.to_owned(),
            place: None,
            is_a_guest: false,
            design: Design::default(),
        }
    }

    fn file_name(&self) -> &str {
        let name = self.path.rsplit(['/', '\\']).next();
        name.unwrap_or(&self.path)
    }

    fn name(&self) -> &str {
        let name = self.file_name();
        name.rsplit_once('.').map_or(name, |(name, _)| name)
    }
}

#[derive(Default)]
pub struct Board {
    pub trouble: Option<Trouble>,
    pub zoom: Option<f32>,
    pages: Vec<Page>,
    is_read: bool,
    tool: Tool,
    focus: Option<String>,
    wanted: Option<String>,
    steps: Vec<Told>,
    moves: Vec<(String, At)>,
    pages_told: bool,
    tool_told: bool,
    focus_told: bool,
    is_tried: bool,
}

impl Board {
    pub fn list(&mut self, designs: &[DesignInfo]) {
        self.is_read = true;
        let mut before = std::mem::take(&mut self.pages);
        for info in designs {
            let known = before.iter().position(|page| page.path == info.path);
            let mut page = known.map_or_else(|| Page::new(&info.path), |at| before.remove(at));
            page.place = page.place.or(info.place);
            self.pages.push(page);
        }
        before.retain(|page| page.is_a_guest);
        self.pages.append(&mut before);
        self.pages_told = false;
        self.settle();
    }

    fn settle(&mut self) {
        let has = |path: &String| self.pages.iter().any(|page| page.path == *path);
        if self.focus.as_ref().is_some_and(|path| !has(path)) {
            self.focus = None;
            self.focus_told = false;
        }
        if let Some(wanted) = self.wanted.take_if(|path| has(path)) {
            self.focus_on(Some(wanted));
            self.step(Order::GoTo);
        }
    }

    pub fn open(&mut self, path: &str) {
        self.wanted = Some(path.to_owned());
        self.settle();
    }

    pub fn add_guest(&mut self, path: &str) {
        if !self.pages.iter().any(|page| page.path == path) {
            self.pages.push(Page {
                is_a_guest: true,
                ..Page::new(path)
            });
            self.pages_told = false;
        }
    }

    pub fn guests(&self) -> impl Iterator<Item = &str> {
        let guests = self.pages.iter().filter(|page| page.is_a_guest);
        guests.map(|page| page.path.as_str())
    }

    pub fn has(&self, path: &str) -> bool {
        self.pages.iter().any(|page| page.path == path)
    }

    pub fn is_empty(&self) -> bool {
        self.is_read && self.pages.is_empty()
    }

    pub fn tool(&self) -> Tool {
        self.tool
    }

    pub fn focused(&self) -> Option<(&str, &Design)> {
        let focus = self.focus.as_ref()?;
        let page = self.pages.iter().find(|page| page.path == *focus)?;
        Some((&page.path, &page.design))
    }

    pub fn focused_mut(&mut self) -> Option<(&str, &mut Design)> {
        let focus = self.focus.as_ref()?;
        let page = self.pages.iter_mut().find(|page| page.path == *focus)?;
        Some((&page.path, &mut page.design))
    }

    pub fn designs(&mut self) -> impl Iterator<Item = (&str, &mut Design)> {
        let pages = self.pages.iter_mut();
        pages.map(|page| (page.path.as_str(), &mut page.design))
    }

    pub fn follow<'a>(&mut self, read: impl Fn(&str) -> Option<(u64, &'a str)>) {
        for page in &mut self.pages {
            let Some((version, text)) = read(&page.path) else {
                continue;
            };
            let is_new = page.design.follow(version, text);
            if is_new && self.focus.as_ref() == Some(&page.path) {
                self.is_tried = false;
            }
        }
    }

    pub fn is_saved(&self) -> bool {
        self.moves.is_empty() && self.pages.iter().all(|page| page.design.is_saved())
    }

    pub fn moves(&mut self) -> Vec<(String, At)> {
        std::mem::take(&mut self.moves)
    }

    fn step(&mut self, order: Order) {
        self.steps.push(Told {
            page: self.focus.clone(),
            order,
        });
    }

    pub fn zoom(&mut self, zoom: Zoom) {
        self.step(Order::Zoom(zoom));
    }

    pub fn hold(&mut self, tool: Tool) {
        self.let_go();
        if tool == Tool::Try && self.focus.is_none() {
            self.focus_on(self.pages.first().map(|page| page.path.clone()));
        }
        self.tool = tool;
        self.tool_told = false;
        self.is_tried = false;
        if tool == Tool::Try {
            self.step(Order::GoTo);
        }
    }

    pub fn fit(&mut self, screen: Screen) {
        if let Some((_, design)) = self.focused_mut() {
            design.fit(screen);
        }
        self.step(Order::GoTo);
    }

    pub fn undo(&mut self, now: f64) {
        if let Some((_, design)) = self.focused_mut() {
            design.undo(now);
        }
        self.is_tried = false;
    }

    fn let_go(&mut self) {
        for page in &mut self.pages {
            page.design.chosen = None;
        }
    }

    fn focus_on(&mut self, path: Option<String>) {
        if self.focus != path {
            self.let_go();
            self.focus = path;
            self.is_tried = false;
        }
        self.focus_told = false;
    }

    fn begin_again(&mut self) {
        for page in &mut self.pages {
            page.design.unshown();
        }
        self.steps.clear();
        self.pages_told = false;
        self.tool_told = false;
        self.focus_told = false;
        self.is_tried = false;
        if self.focus.is_some() {
            self.step(Order::GoTo);
        }
    }

    pub fn hear(&mut self, heard: Heard) {
        let Heard { page, said } = heard;
        match said {
            Said::Ready => self.begin_again(),
            Said::Zoomed(zoom) => self.zoom = Some(zoom),
            Said::Focused => self.focus_on(page),
            Said::Left => self.let_go(),
            Said::Escaped => {}
            Said::Stopped => self.hold(Tool::Look),
            Said::Moved(at) => {
                let known = self.pages.iter_mut();
                let mut known = known.filter(|known| Some(&known.path) == page.as_ref());
                if let Some(page) = known.next() {
                    page.place = Some(at);
                    if !page.is_a_guest {
                        self.moves.push((page.path.clone(), at));
                    }
                }
            }
            Said::Went(name) => {
                let mut known = self.pages.iter();
                let to = known.find(|page| page.file_name().eq_ignore_ascii_case(&name));
                if let Some(path) = to.map(|page| page.path.clone()) {
                    self.focus_on(Some(path));
                    self.step(Order::GoTo);
                }
            }
            Said::Picked(look) => {
                self.focus_on(page);
                self.let_go();
                if let Some((_, design)) = self.focused_mut() {
                    design.picked(look);
                }
            }
        }
    }

    pub fn orders(&mut self) -> Vec<Told> {
        let mut told = Vec::new();
        let mut tell = |page: Option<&str>, order| {
            told.push(Told {
                page: page.map(str::to_owned),
                order,
            });
        };
        if !std::mem::replace(&mut self.pages_told, true) {
            let spots = self.pages.iter().map(|page| Spot {
                page: page.path.clone(),
                name: page.name().to_owned(),
                at: page.place,
            });
            tell(None, Order::Pages(spots.collect()));
        }
        if !std::mem::replace(&mut self.tool_told, true) {
            tell(None, Order::Hold(self.tool));
        }
        for page in &mut self.pages {
            for order in page.design.orders() {
                tell(Some(&page.path), order);
            }
        }
        if !std::mem::replace(&mut self.focus_told, true) {
            tell(self.focus.as_deref(), Order::Focus);
        }
        if self.tool == Tool::Try
            && !self.is_tried
            && let Some((path, design)) = self.focused()
            && design.is_known()
        {
            tell(Some(path), Order::Try(design.in_use()));
            self.is_tried = true;
        }
        told.append(&mut self.steps);
        told
    }
}

#[cfg(test)]
mod tests;
