use appcui::graphics::Surface;

use crate::look::{bold, colors, ink};
use crate::stage::card::{BEFORE, Card, inside};
use crate::text::width::{cut, cut_start, width_of};
use crate::text::{Row, Run, write};

const KEYS: &str = "↑ ↓ choose   enter confirm   esc stop";

impl Card {
    pub fn paint(&self, surface: &mut Surface, has_focus: bool) {
        let p = colors();
        let area = self.area;
        let width = inside(area.width());
        let left = area.left() + BEFORE;
        let height = self.body_height();
        let shown = self.body.iter().skip(self.first).take(height);
        for (y, row) in (area.top() + 1..).zip(shown) {
            row.paint(surface, left, y, width as u32);
        }
        let hidden = self.last_first() - self.first;
        if hidden > 0 {
            let more = format!("↓ {hidden} more");
            let place = area.right() + 1 - BEFORE - more.chars().count() as i32;
            write(surface, place, area.bottom() - 1, &more, ink(p.yellow));
        }
        let top = self.first_option_row();
        for place in 0..=self.options.len() {
            self.paint_option(surface, place, top + place as i32, width, has_focus);
        }
        let keys = cut(KEYS, width.saturating_sub(12));
        write(surface, left, area.bottom() - 1, &keys, ink(p.muted));
    }

    fn paint_option(
        &self,
        surface: &mut Surface,
        place: usize,
        y: i32,
        width: usize,
        has_focus: bool,
    ) {
        let p = colors();
        let is_chosen = self.selected == place;
        let (sign, number, text) = if is_chosen {
            ("› ", bold(p.accent_text), bold(p.strong))
        } else {
            ("  ", ink(p.muted), ink(p.text))
        };
        let room = width.saturating_sub(5);
        let written = self.words.text();
        let is_own = place == self.options.len();
        let (words, look) = match self.options.get(place) {
            Some(option) => (cut(option, room), text),
            None if written.is_empty() => (cut(self.own_words, room), ink(p.muted)),
            None => (cut_start(written, room.saturating_sub(1)), text),
        };
        let mut row = Row::new(vec![
            Run::new(format!("{sign}{} ", place + 1), number),
            Run::new(" ", look),
            Run::new(&words, look),
        ]);
        row.back = is_chosen.then_some(p.selected);
        let left = self.area.left() + BEFORE;
        row.paint(surface, left, y, width as u32);
        if is_own && is_chosen && has_focus {
            let after = &written[self.words.cursor()..];
            let from_end = width_of(after);
            let shown = if written.is_empty() {
                0
            } else {
                width_of(&words).saturating_sub(from_end)
            };
            surface.set_cursor(left + 5 + shown as i32, y);
        }
    }
}
