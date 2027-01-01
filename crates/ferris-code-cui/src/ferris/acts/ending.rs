use std::f64::consts::TAU;

use crate::ferris::body::{Eyes, Mouth, Pose};
use crate::ferris::show::Show;
use crate::look::{between, colors};
use crate::pixels::{fract, grain, swing};

const STAR: [&str; 3] = [".y.", "yyy", ".y."];
const SWEAT: [&str; 2] = ["b.", "bb"];
const CONFETTI: u32 = 22;
const NOTE: [&str; 4] = [".pp", ".p.", "pp.", "pp."];
const CLOUD: [&str; 4] = ["...sss.....", ".sssssss...", "sssssssssss", ".sssssssss."];

pub fn cheers(show: &mut Show<'_>) {
    let time = show.time;
    let along = (fract(time / 1.3) * 1.3 / 0.75).min(1.0);
    let height = 4.0 * along * (1.0 - along);
    let p = colors();
    let inks = [p.yellow, p.green, p.blue, p.function, p.red];
    for piece in 0..CONFETTI {
        let i = f64::from(piece);
        let down = fract(time / (3.0 + grain(i, 1.0)) + grain(i, 2.0));
        let x = -18.0 + 36.0 * grain(i, 3.0) + 1.5 * swing(time + i, 1.7);
        show.dot(x, -20.0 + 20.0 * down, inks[piece as usize % inks.len()]);
    }
    let pose = Pose::default()
        .at(0.0, -3.0 * height)
        .face(Eyes::Glad, Mouth::Grin)
        .left(0.0, -2.0 - height)
        .right(0.0, -2.0 - height);
    show.crab(pose);
}

pub fn waves_a_flag(show: &mut Show<'_>) {
    let (time, part) = (show.time, show.part());
    let p = colors();
    let pose = Pose::default()
        .at(-7.0 * part, 0.0)
        .face(Eyes::Glad, Mouth::Smile)
        .right(swing(time, 1.8), part * -0.5)
        .shuts(false, true);
    show.crab(pose);
    if part < 0.5 {
        return;
    }
    let (wrist, palm) = pose.claw(true);
    let (x, top) = (wrist - 0.5, palm - 9.0);
    show.line((x, palm + 1.0), (x, top), p.secondary);
    for column in 0..8 {
        let far = f64::from(column);
        let wave = swing(time - far * 0.12, 1.1) * far / 6.0;
        for row in 0..5 {
            let is_mark = matches!((column, row), (1, 2) | (2, 3) | (3, 2) | (4, 1));
            let color = if is_mark { p.strong } else { p.green };
            show.dot(x + 1.0 + far, top + f64::from(row) + wave, color);
        }
    }
}

pub fn dances(show: &mut Show<'_>) {
    let time = show.time;
    let beat = swing(time, 1.4);
    let pose = Pose::default()
        .at(3.0 * beat, -(swing(time, 0.7).max(0.0)).round())
        .face(Eyes::Glad, Mouth::Grin)
        .left(0.0, -1.5 + 2.5 * beat)
        .right(0.0, -1.5 - 2.5 * beat)
        .strides(time / 0.7);
    show.crab(pose);
    for (i, x) in [(0.0, -17.0), (0.5, 14.0)] {
        let up = fract(time / 2.8 + i);
        show.art(x + swing(time + i, 1.4), -10.0 - 9.0 * up, &NOTE);
    }
}

pub fn sees_stars(show: &mut Show<'_>) {
    let time = show.time;
    let p = colors();
    let star = |i: u32| (time / 2.2 + f64::from(i) / 3.0) * TAU;
    let paint = |show: &mut Show<'_>, in_front: bool| {
        for turn in (0..3)
            .map(star)
            .filter(|turn| (turn.sin() > 0.0) == in_front)
        {
            let (x, y) = (9.0 * turn.cos(), -16.5 + 2.0 * turn.sin());
            let light = if in_front { 0.0 } else { 0.5 };
            let color = between(p.yellow, p.sidebar, light);
            show.painted(x - 1.0, y - 1.0, &STAR, |letter| {
                (letter == 'y').then_some(color)
            });
        }
    };
    paint(show, false);
    let pose = Pose::default()
        .at(1.5 * swing(time, 2.2), 0.0)
        .face(Eyes::Hurt, Mouth::Sad)
        .left(1.0, 5.0)
        .right(-1.0, 5.0);
    show.crab(pose);
    paint(show, true);
}

pub fn stands_in_the_rain(show: &mut Show<'_>) {
    let time = show.time;
    let p = colors();
    let pose = Pose::default()
        .face(Eyes::Low, Mouth::Sad)
        .left(1.0, 4.0)
        .right(-1.0, 4.0);
    show.crab(pose);
    let x = 3.0 * swing(time, 7.0) - 5.5;
    for drop in 0..9 {
        let i = f64::from(drop);
        let down = fract(time / 0.6 + grain(i, 5.0));
        let place = x + 0.5 + i * 1.25;
        let y = -16.0 + 4.0 * down;
        let color = between(p.blue, p.sidebar, 0.25);
        show.dot(place, y, color);
        show.dot(place, y - 1.0, color);
    }
    show.art(x, -20.0, &CLOUD);
}

pub fn sweats(show: &mut Show<'_>) {
    let time = show.time;
    let gaze = if fract(time / 1.6) < 0.5 { -1.0 } else { 1.0 };
    let shiver = if fract(time / 0.3) < 0.5 { 0.0 } else { 1.0 };
    let pose = Pose::default()
        .at(shiver, 0.0)
        .face(Eyes::Open, Mouth::Flat)
        .looks(gaze)
        .left(2.0, 3.0)
        .right(-2.0, 3.0);
    show.crab(pose);
    for (i, side) in [(0.0, -1.0), (0.5, 1.0)] {
        let down = fract(time / 1.7 + i);
        let (x, y) = (side * (8.0 + 3.0 * down), -14.0 + 9.0 * down);
        show.art(x, y, &SWEAT);
    }
}
