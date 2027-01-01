use appcui::graphics::{Character, Color, Surface};

use crate::look::{between, colors, ink};
use crate::pixels::swing;
use crate::stage::conversation::Conversation;
use crate::text::write;

const A_PULSE: f64 = 1.6;

impl Conversation {
    pub fn paint(&self, surface: &mut Surface, now: f64, is_still: bool) {
        let area = self.area;
        let first = self.first_row();
        for inside in 0..area.height {
            let Some(row) = self.cells.row(first + inside) else {
                continue;
            };
            let y = area.top + inside as i32;
            row.paint(surface, area.left, y, area.width as u32);
            if row.pulses {
                pulse(surface, area.left - 2, y, now, is_still);
            }
            if self.pointed == Some(first + inside) && row.act.is_some() {
                self.shade(surface, y, 0, area.width, colors().surface);
            }
            let gutter = usize::from(row.gutter);
            let selected = self.selection.as_ref();
            let selected = selected.and_then(|s| s.columns_of(first + inside, gutter));
            if let Some((from, to)) = selected {
                self.shade(surface, y, from, to.min(row.width()), colors().input_border);
            }
        }
        self.paint_bar(surface);
    }

    pub fn point(&mut self, x: i32, y: i32) -> bool {
        let row = self.row_at(y).filter(|_| self.act_at(x, y).is_some());
        std::mem::replace(&mut self.pointed, row) != row
    }

    fn shade(&self, surface: &mut Surface, y: i32, from: usize, to: usize, back: Color) {
        for column in from..to {
            let x = self.area.left + column as i32;
            if let Some(known) = surface.char(x, y).copied() {
                let shaded = Character {
                    background: back,
                    ..known
                };
                surface.write_char(x, y, shaded);
            }
        }
    }

    fn paint_bar(&self, surface: &mut Surface) {
        let Some((place, long)) = self.bar() else {
            return;
        };
        let p = colors();
        for inside in 0..self.area.height as i32 {
            if (place..place + long).contains(&inside) {
                let y = self.area.top + inside;
                write(surface, self.area.edge, y, "▐", ink(p.input_border));
            }
        }
    }
}

fn pulse(surface: &mut Surface, x: i32, y: i32, now: f64, is_still: bool) {
    let p = colors();
    let light = if is_still {
        1.0
    } else {
        0.6 + 0.4 * swing(now, A_PULSE)
    };
    write(surface, x, y, "●", ink(between(p.bg, p.accent, light)));
}
