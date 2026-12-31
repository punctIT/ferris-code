use appcui::prelude::*;

use crate::app::rooms::{WIDEST, narrowest};
use crate::desk::{Panel, Shared};
use crate::look::{colors, on};

#[CustomControl(overwrite = OnPaint + OnKeyPressed + OnMouseEvent, emit = Moved + Dropped)]
pub struct Edge {
    desk: Shared,
    panel: Panel,
    is_held: bool,
    is_near: bool,
}

impl Edge {
    pub fn new(desk: Shared, panel: Panel) -> Self {
        Self {
            base: ControlBase::new(layout!("x:0,y:0,w:1,h:1"), true),
            desk,
            panel,
            is_held: false,
            is_near: false,
        }
    }

    fn move_by(&mut self, columns: i32) {
        let mut desk = self.desk.write();
        let (width, columns) = match self.panel {
            Panel::Sessions => (&mut desk.saved.sessions_width, columns),
            Panel::Details => (&mut desk.saved.details_width, -columns),
        };
        let narrowest = narrowest(self.panel);
        let wanted = i32::from(*width).clamp(narrowest, WIDEST) + columns;
        *width = wanted.clamp(narrowest, WIDEST) as u16;
    }
}

impl OnPaint for Edge {
    fn on_paint(&self, surface: &mut Surface, _: &Theme) {
        let p = colors();
        let is_shown = self.is_held || self.is_near || self.has_focus();
        let sign = if is_shown { '│' } else { ' ' };
        surface.clear(Character::with_attributes(sign, on(p.bg, p.accent)));
    }
}

impl OnKeyPressed for Edge {
    fn on_key_pressed(&mut self, key: Key, _: char) -> EventProcessStatus {
        let columns = match key.code {
            KeyCode::Left => -1,
            KeyCode::Right => 1,
            _ => return EventProcessStatus::Ignored,
        };
        self.move_by(columns);
        self.desk.write().keep();
        self.raise_event(edge::Events::Moved);
        EventProcessStatus::Processed
    }
}

impl OnMouseEvent for Edge {
    fn on_mouse_event(&mut self, event: &MouseEvent) -> EventProcessStatus {
        match event {
            MouseEvent::Enter => self.is_near = true,
            MouseEvent::Leave => self.is_near = false,
            MouseEvent::Pressed(_) => self.is_held = true,
            MouseEvent::Released(_) => {
                self.is_held = false;
                self.desk.write().keep();
                self.raise_event(edge::Events::Dropped);
            }
            MouseEvent::Drag(data) if data.x != 0 => {
                self.move_by(data.x);
                self.raise_event(edge::Events::Moved);
            }
            MouseEvent::Wheel(_) | MouseEvent::Over(_) | MouseEvent::Drag(_) => {
                return EventProcessStatus::Ignored;
            }
            MouseEvent::DoubleClick(_) => {}
        }
        EventProcessStatus::Processed
    }
}
