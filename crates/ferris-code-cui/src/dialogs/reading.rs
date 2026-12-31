use appcui::prelude::*;

use crate::desk::Shared;
use crate::panels::{Sheet, Source};

const NARROWEST: u32 = 40;
const WIDEST: u32 = 98;
const SIDES: u32 = 8;
const AROUND: u32 = 4;
const LOWEST: u32 = 10;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tall {
    AsItsWords,
    AsTheScreen,
}

#[ModalWindow(response = bool)]
pub struct Page {}

pub fn read(desk: &Shared, title: &str, tall: Tall, source: Source) {
    let (width, height) = {
        let desk = desk.read();
        let width = desk.wide.saturating_sub(SIDES).clamp(NARROWEST, WIDEST);
        let words = || source(&desk, Sheet::inner_width(width.saturating_sub(AROUND)));
        let height = match tall {
            Tall::AsItsWords => words().len() as u32 + AROUND,
            Tall::AsTheScreen => desk.room,
        };
        (width, height.min(desk.room).max(LOWEST))
    };
    let mut page = Page {
        base: ModalWindow::with_type(
            title,
            Layout::aligned(Alignment::Center, width, height),
            window::Flags::Sizeable,
            window::Type::Rounded,
            window::Background::Normal,
        ),
    };
    let sheet = Sheet::inside(desk.clone(), layout!("l:1,t:1,r:1,b:1"), source);
    page.add(sheet);
    page.show();
}
