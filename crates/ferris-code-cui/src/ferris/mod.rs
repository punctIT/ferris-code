mod acts;
pub mod beach;
mod body;
mod corner;
mod mood;
mod show;
#[cfg(test)]
mod tests;
pub mod tiny;

use crate::desk::Desk;
use crate::ferris::show::Show;
use crate::pixels::Canvas;

pub use corner::{HEIGHT, Nest, nest};
pub use mood::{FALLS_ASLEEP, Feelings, Mood};

const AN_ACT: f64 = 10.0;
const A_STILL: f64 = 4.5;

pub fn paint(canvas: &mut Canvas, desk: &Desk, at: (f64, f64), room: f64) {
    let (mood, since) = desk.ferris.now(desk);
    let since = if desk.saved.is_still {
        None
    } else {
        Some(since)
    };
    play(canvas, at, room, mood, since);
}

fn play(canvas: &mut Canvas, (x, ground): (f64, f64), room: f64, mood: Mood, since: Option<f64>) {
    let acts = acts::of(mood);
    let since = since.unwrap_or(A_STILL).max(0.0);
    let act = acts[(since / AN_ACT) as usize % acts.len()];
    act(&mut Show {
        canvas,
        x,
        ground,
        room,
        time: since % AN_ACT,
    });
}
