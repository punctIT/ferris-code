use appcui::graphics::{Character, Color, Rect, Surface};

use crate::look::{colors, ink, on};

pub fn paint(surface: &mut Surface, area: Rect, edge: Color) {
    let p = colors();
    let inner = Character::with_attributes(' ', on(p.surface, p.surface));
    let whole = Rect::new(area.left(), area.top() + 1, area.right(), area.bottom() - 1);
    surface.fill_rect(whole, inner);
    for (y, sign) in [(area.top(), '▄'), (area.bottom(), '▀')] {
        let half = Character::with_attributes(sign, ink(p.surface));
        surface.fill_horizontal_line_with_size(area.left(), y, area.width(), half);
    }
    for y in area.top() + 1..area.bottom() {
        let line = Character::with_attributes('▌', on(p.surface, edge));
        surface.write_char(area.left(), y, line);
    }
}
