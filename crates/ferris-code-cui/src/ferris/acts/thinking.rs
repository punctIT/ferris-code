use std::f64::consts::TAU;

use crate::ferris::acts::idle::breath;
use crate::ferris::body::{Eyes, Mouth, Pose, ink};
use crate::ferris::show::Show;
use crate::look::{between, colors};
use crate::pixels::{fract, swing};

const LAMP: [&str; 5] = [".yyy.", "yywyy", "yyyyy", ".yyy.", ".sss."];
const BOOK: [&str; 6] = [
    ".wwwww.wwwww.",
    "bwsssw.wsswwb",
    "bwwwww.wwwwwb",
    "bwssww.wssswb",
    "bwwwww.wwwwwb",
    "bbbbbbbbbbbbb",
];

pub fn ponders(show: &mut Show<'_>) {
    let (time, part) = (show.time, show.part());
    let has_an_idea = time > 7.0;
    let pose = Pose::default().at(-3.0 * part, breath(time)).looks(1.0);
    let pose = if has_an_idea {
        pose.face(Eyes::Wide, Mouth::Round).right(0.0, -3.0 * part)
    } else {
        let tap = swing(time, 1.2);
        pose.face(Eyes::Open, Mouth::Flat)
            .right(-3.0 * part, part * (4.0 + tap))
    };
    show.crab(pose);
    if has_an_idea {
        show.art(6.0, -20.0, &LAMP);
        return;
    }
    let color = colors().secondary;
    let puffs = [
        (6.0, -15.0),
        (8.0, -17.0),
        (11.0, -18.0),
        (14.0, -18.0),
        (17.0, -18.0),
    ];
    let shown = (fract(time / 3.2) * 7.0) as usize;
    for (place, (x, y)) in puffs.into_iter().enumerate().take(shown) {
        if place > 1 {
            show.blob(x, y, color);
        } else {
            show.dot(x, y, color);
        }
    }
}

pub fn reads(show: &mut Show<'_>) {
    let (time, part) = (show.time, show.part());
    let line = fract(time / 1.6);
    let gaze = if line < 0.8 {
        (line * 3.0).floor() - 1.0
    } else {
        -1.0
    };
    let pose = Pose::default()
        .at(0.0, breath(time))
        .face(Eyes::Low, Mouth::Flat)
        .looks(gaze)
        .left(5.0 * part, 6.0 * part)
        .right(-5.0 * part, 6.0 * part);
    show.crab(pose);
    let down = (1.0 - part) * 7.0;
    show.art(-6.5, -6.0 + down, &BOOK);
    let page = fract(time / 3.2) * 3.2;
    if page < 0.6 && part > 0.9 {
        let x = 5.0 - 11.0 * page / 0.6;
        let color = colors().secondary;
        show.line((x, -7.0), (x, -2.0), color);
    }
}

pub fn conjures(show: &mut Show<'_>) {
    let (time, part) = (show.time, show.part());
    let p = colors();
    let lights = [p.accent_text, p.blue, p.yellow, p.function];
    let place = |i: usize| (time / 2.6 + i as f64 / lights.len() as f64) * TAU;
    let spot = |turn: f64| (12.0 * turn.cos() * part, -17.0 + 2.4 * turn.sin());
    let behind = |turn: f64| turn.sin() < 0.0;
    for (i, light) in lights.into_iter().enumerate() {
        let turn = place(i);
        if behind(turn) {
            let (x, y) = spot(turn);
            show.dot(x, y, between(light, p.sidebar, 0.45));
        }
    }
    let lift = -2.5 * part;
    let pose = Pose::default()
        .at(0.0, breath(time))
        .face(Eyes::Open, Mouth::Smile)
        .looks(place(0).cos().round())
        .left(0.0, lift + swing(time, 1.3))
        .right(0.0, lift - swing(time, 1.3));
    show.crab(pose);
    for (i, light) in lights.into_iter().enumerate() {
        let turn = place(i);
        if !behind(turn) {
            let (x, y) = spot(turn);
            show.blob(x, y, light);
        }
    }
    if fract(time / 1.3) < 0.2 {
        let glint = ink('w').unwrap_or(p.strong);
        show.dot(8.0 * swing(time, 5.1), -19.0, glint);
    }
}
