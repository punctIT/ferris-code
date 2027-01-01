use appcui::graphics::{Character, Color, Surface};

use crate::look::{ink, on};
use crate::pixels::Canvas;

impl Canvas {
    pub fn paint(&self, surface: &mut Surface, left: i32, top: i32) {
        for row in 0..self.height / 2 {
            for column in 0..self.width {
                let (upper, lower) = (self.at(column, 2 * row), self.at(column, 2 * row + 1));
                if let Some(cell) = cell(upper, lower) {
                    surface.write_char(left + column as i32, top + row as i32, cell);
                }
            }
        }
    }
}

fn cell(upper: Option<Color>, lower: Option<Color>) -> Option<Character> {
    let (sign, look) = match (upper, lower) {
        (None, None) => return None,
        (Some(upper), None) => ('▀', ink(upper)),
        (None, Some(lower)) => ('▄', ink(lower)),
        (Some(upper), Some(lower)) if upper == lower => (' ', on(upper, upper)),
        (Some(upper), Some(lower)) => ('▄', on(upper, lower)),
    };
    Some(Character::with_attributes(sign, look))
}
