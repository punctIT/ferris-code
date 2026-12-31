use appcui::prelude::*;

use crate::desk::{Action, Shared};
use crate::ferris::tiny;
use crate::look::colors;

pub const HEIGHT: u32 = 3;

const EDGE: u32 = 2;

#[CustomControl(overwrite = OnPaint + OnKeyPressed + OnMouseEvent, emit = Poked)]
pub struct Nest {
    desk: Shared,
}

impl Nest {
    pub fn new(desk: Shared, layout: Layout) -> Self {
        Self {
            base: ControlBase::new(layout, true),
            desk,
        }
    }

    fn poke(&mut self) -> EventProcessStatus {
        self.desk.wish(Action::Poke);
        self.raise_event(nest::Events::Poked);
        EventProcessStatus::Processed
    }
}

impl OnPaint for Nest {
    fn on_paint(&self, surface: &mut Surface, _: &Theme) {
        let p = colors();
        surface.clear(Character::new(' ', p.text, p.sidebar, CharFlags::None));
        let desk = self.desk.read();
        let track = self.size().width.saturating_sub(2 * EDGE);
        let room = track.saturating_sub(tiny::WIDTH);
        tiny::paint(surface, &desk, (EDGE as i32, 1), room);
    }
}

impl OnKeyPressed for Nest {
    fn on_key_pressed(&mut self, key: Key, _: char) -> EventProcessStatus {
        match key.code {
            KeyCode::Enter | KeyCode::Space => self.poke(),
            _ => EventProcessStatus::Ignored,
        }
    }
}

impl OnMouseEvent for Nest {
    fn on_mouse_event(&mut self, event: &MouseEvent) -> EventProcessStatus {
        match event {
            MouseEvent::Pressed(_) => self.poke(),
            _ => EventProcessStatus::Ignored,
        }
    }
}
