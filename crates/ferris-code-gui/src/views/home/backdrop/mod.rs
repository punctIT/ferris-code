mod gpu;
mod picture;

use eframe::egui::{Painter, Rect};

use crate::themes::{Background, Scene};
use crate::ui::motion::frame_pacing;
use crate::ui::theme::{self, color};
use crate::views::home::backdrop::gpu::Play;
use crate::views::home::tide::Tide;

pub use gpu::install;

#[derive(Debug, Clone, Copy)]
pub struct Look {
    pub presence: f32,
    pub hush: f32,
}

pub(super) fn paint(p: &Painter, background: &Background, stage: Rect, tide: Tide, look: Look) {
    let canvas = p.ctx().content_rect();
    let picture = background.picture(theme::is_light());
    let play = match background.scene {
        _ if picture.is_some() => None,
        Scene::Beach => Some(Play::Beach),
        Scene::Lights => Some(Play::Lights),
        Scene::None => None,
    };
    if let Some(play) = play {
        gpu::paint(p, play, canvas, stage, tide.time, look);
        if tide.moves {
            frame_pacing::next_frame(p.ctx(), frame_pacing::QUIET);
        }
        return;
    }
    p.rect_filled(canvas, 0, color::bg());
    if let Some(picture) = picture {
        picture::paint(p, picture, background, canvas, stage, tide.moves, look);
    }
}
