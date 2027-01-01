use std::cell::{Cell, RefCell};

use appcui::prelude::*;

use crate::app::does;
use crate::desk::{Action, Desk, Shared};
use crate::look::colors;
use crate::panels::listing::Listing;
use crate::platform::keys::Stroke;
use crate::text::Row;

const EDGE: i32 = 2;

pub type Source = Box<dyn Fn(&Desk, usize) -> Vec<Row>>;

#[CustomControl(overwrite = OnPaint + OnKeyPressed + OnMouseEvent, emit = Wish + Typed)]
pub struct Sheet {
    desk: Shared,
    source: Source,
    listing: RefCell<Listing>,
    seen: Cell<Option<(u64, u32, u64)>>,
    is_inside: bool,
    typed: Option<Stroke>,
}

impl Sheet {
    pub fn beside(desk: Shared, layout: Layout, source: Source) -> Self {
        Self::new(desk, layout, source, false)
    }

    pub fn inside(desk: Shared, layout: Layout, source: Source) -> Self {
        Self::new(desk, layout, source, true)
    }

    fn new(desk: Shared, layout: Layout, source: Source, is_inside: bool) -> Self {
        Self {
            base: ControlBase::new(layout, true),
            desk,
            source,
            listing: RefCell::default(),
            seen: Cell::new(None),
            is_inside,
            typed: None,
        }
    }

    pub fn inner_width(width: u32) -> usize {
        (width as usize).saturating_sub(2 * EDGE as usize)
    }

    pub fn typed(&mut self) -> Option<Stroke> {
        self.typed.take()
    }

    fn does(&mut self, action: Option<Action>) -> EventProcessStatus {
        if let Some(action) = action {
            self.desk.wish(action);
            if self.is_inside {
                does(&self.desk);
            } else {
                self.raise_event(sheet::Events::Wish);
            }
        }
        EventProcessStatus::Processed
    }
}

impl OnPaint for Sheet {
    fn on_paint(&self, surface: &mut Surface, _: &Theme) {
        let p = colors();
        let back = if self.is_inside { p.surface } else { p.sidebar };
        surface.clear(Character::new(' ', p.text, back, CharFlags::None));
        let size = self.size();
        let width = Self::inner_width(size.width);
        let desk = self.desk.read();
        let seen = (desk.marks.count(), size.width, desk.now() as u64);
        let mut listing = self.listing.borrow_mut();
        if self.seen.replace(Some(seen)) != Some(seen) {
            listing.fill((self.source)(&desk, width), width);
        }
        listing.resize(size.height as usize);
        surface.set_origin(EDGE, 0);
        listing.paint(surface, self.has_focus());
    }
}

impl OnKeyPressed for Sheet {
    fn on_key_pressed(&mut self, key: Key, character: char) -> EventProcessStatus {
        let key = Stroke::new(key, character);
        let listing = self.listing.get_mut();
        let page = listing.page();
        match key.code {
            _ if key.ctrl || key.alt => return EventProcessStatus::Ignored,
            KeyCode::Up | KeyCode::Left => listing.step(false),
            KeyCode::Down | KeyCode::Right => listing.step(true),
            KeyCode::PageUp => listing.scroll(-page),
            KeyCode::PageDown => listing.scroll(page),
            KeyCode::Home => listing.scroll(isize::MIN / 2),
            KeyCode::End => listing.scroll(isize::MAX / 2),
            KeyCode::Enter | KeyCode::Space => {
                let chosen = listing.chosen();
                return self.does(chosen);
            }
            _ if key.letter.is_some() && !self.is_inside => {
                self.typed = Some(key);
                self.raise_event(sheet::Events::Typed);
            }
            _ => return EventProcessStatus::Ignored,
        }
        EventProcessStatus::Processed
    }
}

impl OnMouseEvent for Sheet {
    fn on_mouse_event(&mut self, event: &MouseEvent) -> EventProcessStatus {
        let listing = self.listing.get_mut();
        let changes = match event {
            MouseEvent::Pressed(data) | MouseEvent::DoubleClick(data) => {
                let action = listing.press(data.x - EDGE, data.y);
                return self.does(action);
            }
            MouseEvent::Over(point) => listing.point(point.x - EDGE, point.y),
            MouseEvent::Leave => listing.point(-1, -1),
            MouseEvent::Wheel(MouseWheelDirection::Up) => {
                listing.scroll(-3);
                true
            }
            MouseEvent::Wheel(MouseWheelDirection::Down) => {
                listing.scroll(3);
                true
            }
            _ => false,
        };
        if changes {
            EventProcessStatus::Processed
        } else {
            EventProcessStatus::Ignored
        }
    }
}
