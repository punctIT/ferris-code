use eframe::egui::epaint::RectShape;
use eframe::egui::{Color32, CornerRadius, Painter, Rect, Stroke, StrokeKind, Vec2, pos2, vec2};

use crate::mascot::MascotState;
use crate::themes::Look;
use crate::ui::images::film::{self, Film, Kind};
use crate::ui::images::pictures::middle_of;
use crate::ui::theme::Palette;
use crate::views::settings::app::appearance::themes::card::ROUND;

const CONTENT: f32 = 0.38;
const OVER_A_PICTURE: f32 = 0.8;
const MASCOT: f32 = 30.0;

pub(super) fn paint(p: &Painter, r: Rect, look: &Look, light: bool, moves: bool) {
    let c = look.palette(light);
    p.rect_filled(r, ROUND, c.bg);
    let picture = look.background.picture(light);
    let picture = picture.and_then(|path| film::play(p.ctx(), path, Kind::Preview, moves));
    if let Some(film) = &picture {
        textured(p, r, film, middle_of(film.size(), r.size()));
        let dim = look.background.dim as f32 / 100.0;
        p.rect_filled(r, ROUND, c.bg.gamma_multiply(dim));
    }
    sidebar(p, r, c, picture.is_some());
    let input = Rect::from_min_max(
        pos2(r.left() + r.width() * CONTENT, r.bottom() - 30.0),
        pos2(r.right() - r.width() * 0.07, r.bottom() - 11.0),
    );
    let bar = Bars { p, r };
    if picture.is_some() {
        let above = input.top() - r.top() - 13.0;
        bar.draw(CONTENT, above, 0.28, c.text);
    } else {
        let faint = c.disabled.gamma_multiply(0.6);
        bar.draw(CONTENT, 13.0, 0.34, c.text);
        bar.draw(CONTENT, 24.0, 0.5, faint);
        bar.draw(CONTENT, 34.0, 0.42, faint);
    }
    let line = Stroke::new(1.0, c.input_border);
    p.rect(input, 5, c.surface, line, StrokeKind::Inside);
    let at = pos2(input.right() - 9.0, input.center().y);
    p.rect_filled(Rect::from_center_size(at, Vec2::splat(9.0)), 3, c.accent);
    mascot(p, input, look, moves);
}

fn mascot(p: &Painter, input: Rect, look: &Look, moves: bool) {
    let Some(mascot) = &look.mascot else {
        return;
    };
    let film = mascot.films(MascotState::Idle).first();
    let film = film.and_then(|path| film::play(p.ctx(), path, mascot.kind(), moves));
    let Some(film) = film else {
        return;
    };
    let size = film.size();
    let size = size * (MASCOT / size.max_elem().max(1.0));
    let feet = pos2(input.right() - 24.0, input.top());
    let at = Rect::from_min_max(
        feet - vec2(size.x / 2.0, size.y),
        feet + vec2(size.x / 2.0, 0.0),
    );
    let whole = Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0));
    let shape = RectShape::filled(at, 0, Color32::WHITE);
    p.add(shape.with_texture(film.picture.id(), whole));
}

fn textured(p: &Painter, r: Rect, film: &Film, part: Rect) {
    let shape = RectShape::filled(r, ROUND, Color32::WHITE);
    p.add(shape.with_texture(film.picture.id(), part));
}

fn sidebar(p: &Painter, r: Rect, c: &Palette, over_a_picture: bool) {
    let side = r.with_max_x(r.left() + r.width() * 0.3);
    let left_only = CornerRadius {
        nw: ROUND,
        sw: ROUND,
        ne: 0,
        se: 0,
    };
    let fill = match over_a_picture {
        true => c.sidebar.gamma_multiply(OVER_A_PICTURE),
        false => c.sidebar,
    };
    p.rect_filled(side, left_only, fill);
    p.vline(side.right(), r.y_range(), Stroke::new(1.0, c.border));
    let bar = Bars { p, r };
    let faint = c.disabled.gamma_multiply(0.6);
    bar.draw(0.05, 12.0, 0.14, c.accent);
    for (y, w) in [(23.0, 0.19), (33.0, 0.15), (43.0, 0.18)] {
        bar.draw(0.05, y, w, faint);
    }
}

struct Bars<'a> {
    p: &'a Painter,
    r: Rect,
}

impl Bars<'_> {
    fn draw(&self, x: f32, y: f32, width: f32, fill: Color32) {
        let r = self.r;
        let at = pos2(r.left() + r.width() * x, r.top() + y);
        let size = vec2(r.width() * width, 4.0);
        self.p.rect_filled(Rect::from_min_size(at, size), 2, fill);
    }
}
