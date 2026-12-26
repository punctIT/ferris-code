use std::path::Path;

use eframe::egui::epaint::RectShape;
use eframe::egui::{Color32, Id, Painter, Rect, TextureHandle};

use crate::themes::Background;
use crate::ui::images::film::{self, Kind};
use crate::ui::images::pictures::middle_of;
use crate::ui::theme::color;
use crate::views::home::backdrop::Look;

const APPEARS_IN: f32 = 0.35;

pub(super) fn paint(
    p: &Painter,
    path: &Path,
    background: &Background,
    canvas: Rect,
    stage: Rect,
    moves: bool,
    look: Look,
) {
    let kind = Kind::Background {
        blur: background.blur,
    };
    let film = film::play(p.ctx(), path, kind, moves);
    let there = Id::unique("backdrop-picture").with(path);
    let there = p
        .ctx()
        .animate_bool_with_time(there, film.is_some(), APPEARS_IN);
    let Some(film) = film else {
        return;
    };
    let shown = look.presence * there;
    let part = middle_of(film.size(), canvas.size());
    let draw = |p: &Painter, texture: &TextureHandle, alpha: f32| {
        let shape = RectShape::filled(canvas, 0, Color32::WHITE.gamma_multiply(alpha));
        p.add(shape.with_texture(texture.id(), part));
    };
    draw(p, &film.picture, shown);
    if let Some(soft) = &film.soft {
        let beside = canvas.with_max_x(stage.left());
        draw(&p.with_clip_rect(beside), soft, shown);
        if look.hush > 0.0 {
            draw(&p.with_clip_rect(stage), soft, shown * look.hush);
        }
    }
    let dim = background.dim as f32 / 100.0;
    p.rect_filled(canvas, 0, color::bg().gamma_multiply(dim * shown));
}
