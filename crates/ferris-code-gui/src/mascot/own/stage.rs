use std::path::PathBuf;

use eframe::egui::epaint::RectShape;
use eframe::egui::{Color32, Id, Painter, Rect, Vec2, pos2, vec2};

use crate::mascot::MascotState;
use crate::mascot::animation::performance::actor::Cue;
use crate::mascot::own::OwnMascot;
use crate::mascot::widget::stage_rect;
use crate::ui::images::film::{self, Film};

const HEIGHT: f32 = 1.5;
const TURN: f64 = 12.0;

#[derive(Clone, Default)]
struct Part {
    cue: Option<Cue>,
    since: f64,
    path: Option<PathBuf>,
    film: Option<Film>,
}

pub fn draw(p: &Painter, box_rect: Rect, mascot: &OwnMascot, cue: Cue, id: Id, frozen: bool) {
    let ctx = p.ctx();
    let id = id.with("own-mascot");
    let now = ctx.input(|i| i.time);
    let mut part: Part = ctx.data(|data| data.get_temp(id)).unwrap_or_default();
    let is_new = !part.cue.is_some_and(|known| known.is_same_act(&cue));
    if is_new {
        part.since = now;
    }
    part.cue = Some(cue);

    let films = mascot.films(cue.state);
    let Some(path) = films.get(act(cue, now - part.since, films.len(), frozen)) else {
        return;
    };
    let kind = mascot.kind();
    if is_new || part.path.as_ref() != Some(path) {
        film::rewind(ctx, path, kind);
        part.path = Some(path.clone());
    }
    if let Some(film) = film::play(ctx, path, kind, !frozen) {
        part.film = Some(film);
    }
    if let Some(film) = &part.film {
        let faces_left = matches!(cue.state, MascotState::Walking { right: false });
        let (left, right) = if faces_left { (1.0, 0.0) } else { (0.0, 1.0) };
        let whole = Rect::from_min_max(pos2(left, 0.0), pos2(right, 1.0));
        let shape = RectShape::filled(place(box_rect, film.size()), 0, Color32::WHITE);
        p.add(shape.with_texture(film.picture.id(), whole));
    }
    ctx.data_mut(|data| data.insert_temp(id, part));
}

pub(super) fn act(cue: Cue, passed: f64, count: usize, frozen: bool) -> usize {
    if frozen || count == 0 {
        return 0;
    }
    let turns = (passed / TURN).max(0.0) as u64;
    let first = cue.take() >> 20;
    (first.wrapping_add(turns) % count as u64) as usize
}

pub(super) fn place(box_rect: Rect, size: Vec2) -> Rect {
    let room = room(box_rect);
    let scale = (room.width() / size.x).min(room.height() / size.y);
    let size = size * scale;
    let min = pos2(box_rect.center().x - size.x / 2.0, room.bottom() - size.y);
    Rect::from_min_size(min, size)
}

pub fn body(box_rect: Rect) -> Rect {
    let room = room(box_rect);
    Rect::from_center_size(room.center(), vec2(0.6 * room.width(), room.height()))
}

fn room(box_rect: Rect) -> Rect {
    let top = box_rect.bottom() - HEIGHT * box_rect.height();
    stage_rect(box_rect)
        .with_min_y(top)
        .with_max_y(box_rect.bottom())
}
