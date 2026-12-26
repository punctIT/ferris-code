pub mod design;
mod hearing;
mod markup;
pub mod stage;
mod style;

use common::DesignInfo;

use crate::platform::web::Trouble;
use crate::state::side_panels::studio::design::Design;
use crate::state::side_panels::studio::stage::{At, Colors, Habits, Order, Spot, Told, Tool};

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
struct Known {
    colors: bool,
    habits: bool,
    pages: bool,
    tool: bool,
    focus: bool,
    trial: bool,
}

#[derive(Default)]
pub struct Board {
    pub trouble: Option<Trouble>,
    pub question: Option<String>,
    habits: Habits,
    pages: Vec<Page>,
    is_read: bool,
    colors: Colors,
    tool: Tool,
    focus: Option<String>,
    wanted: Option<String>,
    steps: Vec<Told>,
    moves: Vec<(String, At)>,
    known: Known,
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
        self.known.pages = false;
        self.settle();
    }

    fn settle(&mut self) {
        let has = |path: &String| self.pages.iter().any(|page| page.path == *path);
        if self.focus.as_ref().is_some_and(|path| !has(path)) {
            self.focus = None;
            self.known.focus = false;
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
        if !self.has(path) {
            self.pages.push(Page {
                is_a_guest: true,
                ..Page::new(path)
            });
            self.known.pages = false;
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

    pub fn focused(&self) -> Option<(&str, &Design)> {
        let focus = self.focus.as_ref()?;
        let page = self.pages.iter().find(|page| page.path == *focus)?;
        Some((&page.path, &page.design))
    }

    fn page(&mut self, path: Option<&String>) -> Option<&mut Page> {
        self.pages.iter_mut().find(|page| Some(&page.path) == path)
    }

    fn focused_mut(&mut self) -> Option<&mut Design> {
        let focus = self.focus.clone();
        self.page(focus.as_ref()).map(|page| &mut page.design)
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
                self.known.trial = false;
            }
        }
    }

    pub fn is_saved(&self) -> bool {
        self.moves.is_empty() && self.pages.iter().all(|page| page.design.is_saved())
    }

    pub fn moves(&mut self) -> Vec<(String, At)> {
        std::mem::take(&mut self.moves)
    }

    pub fn wear(&mut self, colors: Colors) {
        if self.colors != colors {
            self.colors = colors;
            self.known.colors = false;
        }
    }

    pub fn arrange(&mut self, habits: Habits) {
        if self.habits != habits {
            self.habits = habits;
            self.known.habits = false;
        }
    }

    fn step(&mut self, order: Order) {
        self.steps.push(Told {
            page: self.focus.clone(),
            order,
        });
    }

    fn hold(&mut self, tool: Tool) {
        self.let_go();
        if tool == Tool::Try && self.focus.is_none() {
            self.focus_on(self.pages.first().map(|page| page.path.clone()));
        }
        self.tool = tool;
        self.known.tool = false;
        self.known.trial = false;
        if tool == Tool::Try {
            self.step(Order::GoTo);
        }
    }

    pub fn take_back(&mut self, now: f64, back: bool) {
        if let Some(design) = self.focused_mut() {
            design.step(now, back);
        }
        self.known.trial = false;
    }

    fn let_go(&mut self) {
        for page in &mut self.pages {
            page.design.chosen = None;
        }
    }

    fn attend(&mut self, path: Option<String>) {
        if self.focus != path {
            self.let_go();
            self.focus = path;
            self.known.trial = false;
        }
    }

    fn focus_on(&mut self, path: Option<String>) {
        self.attend(path);
        self.known.focus = false;
    }

    pub fn orders(&mut self) -> Vec<Told> {
        let mut told = Vec::new();
        let mut tell = |page: Option<&str>, order| {
            told.push(Told {
                page: page.map(str::to_owned),
                order,
            });
        };
        if !std::mem::replace(&mut self.known.colors, true) {
            tell(None, Order::Colors(self.colors.clone()));
        }
        if !std::mem::replace(&mut self.known.habits, true) {
            tell(None, Order::Arrange(self.habits));
        }
        if !std::mem::replace(&mut self.known.pages, true) {
            let spots = self.pages.iter().map(|page| Spot {
                page: page.path.clone(),
                name: page.name().to_owned(),
                at: page.place,
            });
            tell(None, Order::Pages(spots.collect()));
        }
        if !std::mem::replace(&mut self.known.tool, true) {
            tell(None, Order::Hold(self.tool));
        }
        for page in &mut self.pages {
            if let Some(order) = page.design.show() {
                tell(Some(&page.path), order);
            }
        }
        if !std::mem::replace(&mut self.known.focus, true) {
            tell(self.focus.as_deref(), Order::Focus);
        }
        if self.tool == Tool::Try
            && !self.known.trial
            && let Some((path, design)) = self.focused()
            && design.is_known()
        {
            tell(Some(path), Order::Try(design.in_use()));
            self.known.trial = true;
        }
        told.append(&mut self.steps);
        told
    }
}

#[cfg(test)]
mod tests;
