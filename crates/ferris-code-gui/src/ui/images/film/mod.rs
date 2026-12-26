mod decoding;
mod reel;
#[cfg(test)]
mod tests;

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use eframe::egui::{Context, Id, TextureHandle, Vec2, ViewportId};

use crate::ui::images::film::reel::Reel;
use crate::ui::motion::frame_pacing;

const KEPT_UNSEEN: Duration = Duration::from_secs(5);
const KEPT_ROUNDS: u64 = 60;
const LONGEST_STEP: Duration = Duration::from_millis(250);
const SLOWEST: f32 = 2.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Kind {
    Background { blur: u32 },
    Mascot { pixelated: bool },
    Preview,
}

#[derive(Clone)]
pub struct Film {
    pub picture: TextureHandle,
    pub soft: Option<TextureHandle>,
}

impl Film {
    pub fn size(&self) -> Vec2 {
        self.picture.resolution_vec2()
    }
}

struct Showing {
    reel: Reel,
    seen: Instant,
    round: u64,
}

#[derive(Default)]
struct Cinema {
    showing: HashMap<(PathBuf, Kind), Showing>,
    round: u64,
}

fn with<R>(ctx: &Context, visit: impl FnOnce(&mut Cinema) -> R) -> R {
    let cinema = ctx.data_mut(|data| {
        let id = Id::unique("films");
        data.get_temp_mut_or_default::<Arc<Mutex<Cinema>>>(id)
            .clone()
    });
    let mut cinema = cinema.lock().unwrap_or_else(PoisonError::into_inner);
    visit(&mut cinema)
}

pub fn play(ctx: &Context, path: &Path, kind: Kind, moves: bool) -> Option<Film> {
    let now = Instant::now();
    let (film, wait) = with(ctx, |cinema| {
        let round = cinema.round;
        let showing = cinema
            .showing
            .entry((path.to_owned(), kind))
            .or_insert_with(|| {
                let ctx = ctx.clone();
                let wake = move || ctx.request_repaint_of(ViewportId::ROOT);
                Showing {
                    reel: Reel::open(path, kind, wake),
                    seen: now,
                    round,
                }
            });
        let passed = now.saturating_duration_since(showing.seen);
        let step = if moves {
            passed.min(LONGEST_STEP)
        } else {
            Duration::ZERO
        };
        showing.seen = now;
        showing.round = round;
        showing.reel.turn(ctx, step);
        (showing.reel.film(), showing.reel.next_in())
    });
    if moves && let Some(wait) = wait {
        let fps = 1.0 / wait.as_secs_f32().max(1.0 / frame_pacing::LIVELY);
        frame_pacing::next_frame(ctx, fps.max(SLOWEST));
    }
    film
}

pub fn rewind(ctx: &Context, path: &Path, kind: Kind) {
    with(ctx, |cinema| {
        if let Some(showing) = cinema.showing.get_mut(&(path.to_owned(), kind)) {
            showing.reel.rewind();
        }
    });
}

pub fn tidy(ctx: &Context) {
    with(ctx, |cinema| {
        cinema.round += 1;
        let round = cinema.round;
        cinema.showing.retain(|_, showing| {
            round - showing.round < KEPT_ROUNDS || showing.seen.elapsed() < KEPT_UNSEEN
        });
    });
}

pub fn forget_all(ctx: &Context) {
    with(ctx, |cinema| cinema.showing.clear());
}
