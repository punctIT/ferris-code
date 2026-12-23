use eframe::egui::{Color32, Painter, Rect, Stroke, StrokeKind, vec2};

use crate::ui::surfaces::drawer::Edge;
use crate::ui::theme::color;

pub const AROUND: f32 = 8.0;
const ROUNDING: u8 = 12;

#[derive(Clone, Copy)]
pub struct FloatingCard {
    edge: Edge,
    room: Rect,
    slot: Rect,
}

impl FloatingCard {
    pub fn new(edge: Edge, room: Rect, shown: f32, whole: f32) -> Self {
        let across = match edge {
            Edge::Left => room.left() + shown - whole..=room.left() + shown,
            Edge::Right => room.right() - shown..=room.right() - shown + whole,
        };
        let slot = Rect::from_x_y_ranges(across, room.y_range());
        Self { edge, room, slot }
    }

    pub fn paint(&self, painter: &Painter, fill: Color32) {
        painter.with_clip_rect(self.room).rect(
            self.area(),
            ROUNDING,
            fill,
            Stroke::new(1.0, color::border()),
            StrokeKind::Inside,
        );
    }

    pub fn straight_part(&self) -> Rect {
        let corners = vec2(0.0, AROUND + f32::from(ROUNDING));
        self.slot.shrink2(corners)
    }

    fn area(&self) -> Rect {
        let mut area = self.slot.shrink2(vec2(0.0, AROUND));
        match self.edge {
            Edge::Left => area.min.x += AROUND,
            Edge::Right => area.max.x -= AROUND,
        }
        area
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_card_keeps_its_size_while_it_slides_in() {
        let room = Rect::from_x_y_ranges(0.0..=1000.0, 0.0..=600.0);
        for (edge, open, straight, away) in [
            (Edge::Left, 8.0..=300.0, 0.0..=300.0, -150.0),
            (Edge::Right, 700.0..=992.0, 700.0..=1000.0, 150.0),
        ] {
            let whole = FloatingCard::new(edge, room, 300.0, 300.0);
            let open = Rect::from_x_y_ranges(open, 8.0..=592.0);
            assert_eq!(whole.area(), open);
            assert_eq!(whole.straight_part().x_range(), straight);
            let half = FloatingCard::new(edge, room, 150.0, 300.0);
            assert_eq!(half.area(), open.translate(vec2(away, 0.0)));
        }
    }
}
