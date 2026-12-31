#[cfg(test)]
mod tests;

use appcui::graphics::Surface;

use crate::desk::{Action, Command, Desk};
use crate::ferris::{self, beach};
use crate::look::{bold, colors, ink};
use crate::pixels::{Canvas, shade};
use crate::text::width::{clean, cut, cut_start, width_of};
use crate::text::{Row, Run};

const WORDS: u32 = 4;
const FOLDER: i32 = 2;
const MARGIN: u32 = 6;
const NARROWEST_BEACH: u32 = 48;
const FERRIS: f64 = 0.4;
const HIS_ROOM: f64 = 9.0;
const HALF_A_CRAB: i32 = 11;
const LONGEST_BRANCH: usize = 24;
const LEAVE: &str = "   ×";

pub struct Home {
    width: u32,
    top: i32,
    beach: Option<u32>,
    composer: i32,
    folder: Row,
}

impl Home {
    pub fn of(desk: &Desk, width: u32, height: u32, composer: u32) -> Self {
        let wide = beach::WIDTH.min(width.saturating_sub(2));
        let has_room = height >= beach::HEIGHT + WORDS + composer;
        let beach = (has_room && wide >= NARROWEST_BEACH).then_some(wide);
        let above = WORDS + beach.map_or(0, |_| beach::HEIGHT);
        let top = (height.saturating_sub(above + composer) / 2) as i32;
        Self {
            width,
            top,
            beach,
            composer: top + above as i32,
            folder: folder(desk, width.saturating_sub(MARGIN) as usize),
        }
    }

    pub fn shows_ferris(&self) -> bool {
        self.beach.is_some()
    }

    pub fn composer_row(&self) -> i32 {
        self.composer
    }

    pub fn act_at(&self, x: i32, y: i32) -> Option<Action> {
        if self.is_on_ferris(x, y) {
            return Some(Action::Poke);
        }
        if y != self.words() + FOLDER {
            return None;
        }
        let column = usize::try_from(x - self.start_of(&self.folder)).ok()?;
        self.folder.act_at(column).map(|act| (**act).clone())
    }

    fn is_on_ferris(&self, x: i32, y: i32) -> bool {
        let (left, wide) = self.beach_place();
        let him = left + (f64::from(wide) * FERRIS) as i32;
        let is_near = (x - him).abs() <= HALF_A_CRAB + HIS_ROOM as i32;
        let rows = self.words() - beach::HEIGHT as i32 / 2 - 2..self.words() - 1;
        self.shows_ferris() && is_near && rows.contains(&y)
    }

    fn beach_place(&self) -> (i32, u32) {
        let wide = self.beach.unwrap_or_default();
        ((self.width - wide) as i32 / 2, wide)
    }

    fn words(&self) -> i32 {
        self.composer - WORDS as i32
    }

    fn start_of(&self, row: &Row) -> i32 {
        (self.width as i32 - row.width() as i32).max(0) / 2
    }

    pub fn paint(&self, surface: &mut Surface, desk: &Desk) {
        let p = colors();
        if self.shows_ferris() && !desk.is_behind_a_dialog() {
            let (left, wide) = self.beach_place();
            let now = if desk.saved.is_still { 0.0 } else { desk.now() };
            let mut canvas = Canvas::new(wide, beach::HEIGHT);
            beach::paint(&mut canvas, shade(p.bg), now);
            let place = (f64::from(wide) * FERRIS, beach::GROUND);
            ferris::paint(&mut canvas, desk, place, HIS_ROOM);
            canvas.paint(surface, left, self.top);
        }
        let greeting = Row::of(desk.greeting.text(), bold(p.strong));
        self.center(surface, self.words(), &greeting);
        self.center(surface, self.words() + FOLDER, &self.folder);
    }

    fn center(&self, surface: &mut Surface, y: i32, row: &Row) {
        row.paint(surface, self.start_of(row), y, row.width() as u32);
    }
}

fn folder(desk: &Desk, width: usize) -> Row {
    let p = colors();
    let choose = Action::Run(Command::Folder);
    if desk.is_chat() {
        return Row::of("A chat, without your files", ink(p.muted));
    }
    let Some(workspace) = desk.place() else {
        let words = Run::new("Choose a folder to work in", ink(p.accent_text));
        return Row::new(vec![words.doing(choose)]);
    };
    let branch = workspace.branch.as_deref().map_or(String::new(), |branch| {
        format!("  · {}", cut(&clean(branch), LONGEST_BRANCH))
    });
    let room = width.saturating_sub(width_of("in ") + width_of(&branch) + width_of(LEAVE));
    Row::new(vec![
        Run::new("in ", ink(p.muted)),
        Run::new(cut_start(&clean(&workspace.folder), room), ink(p.text)).doing(choose),
        Run::new(branch, ink(p.muted)),
        Run::new(LEAVE, ink(p.muted)).doing(Action::LeaveFolder),
    ])
}
