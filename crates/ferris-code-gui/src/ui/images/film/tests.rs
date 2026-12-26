use std::fs::File;
use std::thread;

use image::codecs::gif::GifEncoder;
use image::{Delay, Frame, Rgba, RgbaImage};

use super::*;

const MASCOT: Kind = Kind::Mascot { pixelated: false };
const PAPER: Kind = Kind::Background { blur: 0 };
const BIT: Duration = Duration::from_millis(100);

struct OnDisk(PathBuf);

impl Drop for OnDisk {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}

fn place(name: &str) -> OnDisk {
    let name = format!("ferris-code-film-{}-{name}", std::process::id());
    OnDisk(std::env::temp_dir().join(name))
}

fn gif(name: &str, side: u32, frames: u8) -> OnDisk {
    let place = place(name);
    let mut encoder = GifEncoder::new(File::create(&place.0).unwrap());
    for n in 0..frames {
        let color = Rgba([n * 40, 0, 255 - n * 40, 255]);
        let picture = RgbaImage::from_pixel(side, side / 2, color);
        let delay = Delay::from_saturating_duration(BIT);
        let frame = Frame::from_parts(picture, 0, 0, delay);
        encoder.encode_frame(frame).unwrap();
    }
    place
}

fn turned(ctx: &Context, reel: &mut Reel, step: Duration) -> usize {
    let before = ctx.tex_manager().read().num_allocated();
    reel.turn(ctx, step);
    thread::sleep(Duration::from_millis(15));
    before
}

fn wait_for(ctx: &Context, reel: &mut Reel) -> Film {
    for _ in 0..400 {
        reel.turn(ctx, Duration::ZERO);
        if let Some(film) = reel.film() {
            return film;
        }
        thread::sleep(Duration::from_millis(5));
    }
    panic!("the film never came");
}

#[test]
fn a_gif_plays_round_and_round_and_can_begin_again() {
    let file = gif("round.gif", 60, 3);
    let ctx = Context::default();
    let mut reel = Reel::open(&file.0, MASCOT, || {});
    let film = wait_for(&ctx, &mut reel);
    assert_eq!(film.size(), Vec2::new(60.0, 30.0));
    assert!(film.soft.is_none());
    assert_eq!(reel.next_in(), Some(BIT));
    reel.turn(&ctx, BIT / 2);
    assert_eq!(reel.next_in(), Some(BIT / 2));
    for _ in 0..7 {
        turned(&ctx, &mut reel, BIT);
    }
    assert_eq!(reel.next_in(), Some(BIT / 2));
    reel.rewind();
    turned(&ctx, &mut reel, Duration::ZERO);
    assert_eq!(reel.next_in(), Some(BIT));
}

#[test]
fn a_still_picture_is_shown_once_and_asks_for_nothing_more() {
    let place = place("still.png");
    RgbaImage::from_pixel(5000, 100, Rgba([9, 9, 9, 255]))
        .save(&place.0)
        .unwrap();
    let ctx = Context::default();
    let mut reel = Reel::open(&place.0, PAPER, || {});
    let film = wait_for(&ctx, &mut reel);
    assert_eq!(film.size(), Vec2::new(2048.0, 41.0));
    assert!(film.soft.is_some());
    turned(&ctx, &mut reel, BIT);
    assert_eq!(reel.next_in(), None);
}

#[test]
fn a_file_that_is_no_picture_shows_nothing_and_rests() {
    let place = place("words.gif");
    std::fs::write(&place.0, "words").unwrap();
    let ctx = Context::default();
    let mut reel = Reel::open(&place.0, PAPER, || {});
    for _ in 0..10 {
        turned(&ctx, &mut reel, BIT);
    }
    assert!(reel.film().is_none());
    assert_eq!(reel.next_in(), None);
}

#[test]
fn films_nobody_looks_at_are_put_away() {
    let file = gif("away.gif", 20, 2);
    let ctx = Context::default();
    let shown = |ctx: &Context| with(ctx, |cinema| cinema.showing.len());
    play(&ctx, &file.0, MASCOT, true);
    play(&ctx, &file.0, PAPER, true);
    assert_eq!(shown(&ctx), 2);
    for _ in 0..2 * KEPT_ROUNDS {
        tidy(&ctx);
    }
    assert_eq!(shown(&ctx), 2);
    with(&ctx, |cinema| {
        for showing in cinema.showing.values_mut() {
            showing.seen -= KEPT_UNSEEN;
        }
    });
    tidy(&ctx);
    assert_eq!(shown(&ctx), 0);
}
