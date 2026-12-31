use std::cell::Cell;
use std::ops::Range;

use appcui::prelude::*;

use crate::look::{colors, ink, on};
use crate::platform::clipboard;
use crate::platform::keys::Stroke;
use crate::text::width::columns;
use crate::text::{Buffer, Step, write};

const HIDDEN: char = '•';
const EDGE: i32 = 1;

#[CustomControl(overwrite = OnPaint + OnKeyPressed + OnMouseEvent)]
pub struct Field {
    text: Buffer,
    hides: bool,
    first: Cell<usize>,
}

impl Field {
    pub fn new(text: &str, layout: Layout) -> Self {
        let mut field = Self {
            base: ControlBase::new(layout, true),
            text: Buffer::default(),
            hides: false,
            first: Cell::new(0),
        };
        field.text.set(text);
        field
    }

    pub fn secret(layout: Layout) -> Self {
        let mut field = Self::new("", layout);
        field.hides = true;
        field
    }

    pub fn written(&self) -> String {
        self.text.text().trim().to_owned()
    }

    pub fn clear(&mut self) {
        self.text = Buffer::default();
    }

    fn shown(&self, c: char) -> char {
        if self.hides { HIDDEN } else { c }
    }

    fn wide(&self, place: Range<usize>) -> usize {
        let text = &self.text.text()[place];
        text.chars().map(|c| columns(self.shown(c))).sum()
    }

    fn first(&self) -> usize {
        let room = (self.size().width as usize).saturating_sub(2 * EDGE as usize + 1);
        let cursor = self.text.cursor();
        let mut first = self.first.get().min(cursor);
        while self.wide(first..cursor) > room {
            let next = self.text.text()[first..].chars().next();
            first += next.map_or(1, char::len_utf8);
        }
        self.first.set(first);
        first
    }

    fn place_at(&self, x: i32) -> usize {
        let first = self.first();
        let mut left = x - EDGE;
        for (at, c) in self.text.text()[first..].char_indices() {
            left -= columns(self.shown(c)) as i32;
            if left < 0 {
                return first + at;
            }
        }
        self.text.text().len()
    }

    fn paste(&mut self) {
        let text = clipboard::paste().unwrap_or_default();
        self.text.write(text.lines().next().unwrap_or_default());
    }
}

impl OnPaint for Field {
    fn on_paint(&self, surface: &mut Surface, _: &Theme) {
        let p = colors();
        let back = Character::with_attributes(' ', on(p.code_bg, p.text));
        surface.clear(back);
        let first = self.first();
        let selected = self.text.selection().unwrap_or(0..0);
        let mut x = EDGE;
        for (at, c) in self.text.text()[first..].char_indices() {
            let look = if selected.contains(&(first + at)) {
                on(p.input_border, p.strong)
            } else {
                ink(p.text)
            };
            x = write(surface, x, 0, self.shown(c).encode_utf8(&mut [0; 4]), look);
        }
        if self.has_focus() {
            let before = self.wide(first..self.text.cursor());
            surface.set_cursor(EDGE + before as i32, 0);
        }
    }
}

impl OnKeyPressed for Field {
    fn on_key_pressed(&mut self, key: Key, character: char) -> EventProcessStatus {
        let key = Stroke::new(key, character);
        match key.code {
            KeyCode::Enter | KeyCode::Up | KeyCode::Down => return EventProcessStatus::Ignored,
            KeyCode::V if key.is_ctrl(KeyCode::V) => self.paste(),
            KeyCode::Insert if key.shift => self.paste(),
            KeyCode::C | KeyCode::X if key.ctrl && !key.alt => {
                let text = self.text.selected().filter(|_| !self.hides);
                if text.is_some_and(clipboard::copy) && key.code == KeyCode::X {
                    self.text.write("");
                }
            }
            _ => {
                if let Some(step) = Step::of(key) {
                    self.text.go(step, key.shift, usize::MAX);
                } else if !self.text.key(key) {
                    return EventProcessStatus::Ignored;
                }
            }
        }
        EventProcessStatus::Processed
    }
}

impl OnMouseEvent for Field {
    fn on_mouse_event(&mut self, event: &MouseEvent) -> EventProcessStatus {
        let (x, selects) = match event {
            MouseEvent::Pressed(data) => (data.x, false),
            MouseEvent::Drag(data) => (data.x, true),
            MouseEvent::DoubleClick(_) => {
                self.text.select_all();
                return EventProcessStatus::Processed;
            }
            _ => return EventProcessStatus::Ignored,
        };
        let place = self.place_at(x);
        self.text.point_at(place, selects);
        EventProcessStatus::Processed
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_key_is_never_drawn() {
        let mut key = Field::secret(layout!("x:0,y:0,w:20,h:1"));
        key.text.write("șsecret");
        assert!(key.written().chars().all(|c| key.shown(c) == HIDDEN));
        assert_eq!(key.wide(0..key.text.text().len()), 7);
        key.clear();
        assert_eq!(key.written(), "");
    }
}
