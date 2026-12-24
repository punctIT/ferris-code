use eframe::egui::{
    CornerRadius, Painter, Pos2, Rangef, Rect, Shadow, Shape, Stroke, Vec2, emath::easing, pos2,
    vec2,
};

use crate::state::popups::notices::Notice;
use crate::ui::theme::{self, color};
use crate::ui::widgets::truncated;

pub(super) const WIDTH: f32 = 224.0;

const PAD: Vec2 = vec2(14.0, 9.0);
const LINE_GAP: f32 = 2.0;
const ROUND: f32 = 12.0;
const TAIL: Vec2 = vec2(9.0, 9.0);
const RISE: f32 = 10.0;

pub(super) fn show(
    painter: &Painter,
    tip: Pos2,
    across: Rangef,
    notice: &Notice,
    waiting: usize,
    hovered: bool,
) -> Rect {
    let here = easing::cubic_out(notice.presence());
    let mut p = painter.clone();
    p.multiply_opacity(here);
    let tip = tip + vec2(0.0, RISE * (1.0 - here));

    let news = notice.news.label();
    let title = match waiting {
        0 => news.to_owned(),
        more => format!("{news} · {more} more"),
    };
    let room = WIDTH - 2.0 * PAD.x;
    let title = truncated(&p, &title, theme::medium(13.5), color::text(), room);
    let tint = color::secondary();
    let session = truncated(&p, &notice.title, theme::sans(12.5), tint, room);
    let words = vec2(
        title.size().x.max(session.size().x),
        title.size().y + LINE_GAP + session.size().y,
    );

    let size = words + 2.0 * PAD;
    let left = (tip.x - size.x / 2.0)
        .min(across.max - size.x)
        .max(across.min);
    let rect = Rect::from_min_size(pos2(left, tip.y - TAIL.y - size.y), size);
    balloon(&p, rect, tip, hovered);
    let top = rect.min + PAD;
    let below = top + vec2(0.0, title.size().y + LINE_GAP);
    p.galley(top, title, color::text());
    p.galley(below, session, tint);
    rect
}

fn balloon(p: &Painter, rect: Rect, tip: Pos2, hovered: bool) {
    let round = CornerRadius::same(ROUND as u8);
    let shadow = Shadow {
        offset: [0, 4],
        blur: 14,
        spread: 0,
        color: theme::shadow(110),
    };
    let line = if hovered {
        color::accent()
    } else {
        color::input_border()
    };
    let line = Stroke::new(1.0, line);
    p.add(shadow.as_shape(rect, round));
    p.rect(
        rect,
        round,
        color::surface(),
        line,
        eframe::egui::StrokeKind::Inside,
    );

    let edge = ROUND + TAIL.x;
    let middle = tip.x.clamp(rect.left() + edge, rect.right() - edge);
    let base = rect.bottom() - 1.0;
    let corners = [
        pos2(middle - TAIL.x, base),
        pos2(tip.x.clamp(middle - TAIL.x, middle + TAIL.x), tip.y),
        pos2(middle + TAIL.x, base),
    ];
    p.add(Shape::convex_polygon(
        corners.to_vec(),
        color::surface(),
        Stroke::NONE,
    ));
    p.add(Shape::line(corners.to_vec(), line));
}
