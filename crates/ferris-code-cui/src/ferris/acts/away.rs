use crate::ferris::acts::idle::breath;
use crate::ferris::body::{Eyes, Mouth, Pose};
use crate::ferris::show::Show;
use crate::look::{between, colors};
use crate::pixels::{fract, rise, swing};

const Z: [&str; 4] = ["ssss", "..s.", ".s..", "ssss"];
const CAP: [&str; 5] = ["w......", ".bb....", ".bbbb..", "bbbbbbb", "wwwwwww"];
const MUG: [&str; 5] = ["wwwww.", "wwwwww", "wwww.w", "wwwwww", "wwww.."];
const FISH: [&str; 3] = ["b.bb.", "bbbkb", "b.bb."];
const PLUG: [&str; 5] = ["yyy..", "yyyww", "yyy..", "yyyww", "yyy.."];
const SOCKET: [&str; 5] = [".bbbb", "kkbbb", ".bbbb", "kkbbb", ".bbbb"];

pub fn sleeps(show: &mut Show<'_>) {
    let time = show.time;
    let is_deep = swing(time, 4.0) > 0.0;
    let mouth = if is_deep { Mouth::Round } else { Mouth::Flat };
    let pose = Pose::default()
        .at(0.0, if is_deep { 0.0 } else { 1.0 })
        .face(Eyes::Shut, mouth)
        .left(1.0, 5.0)
        .right(-1.0, 5.0);
    show.crab(pose);
    show.art(-4.0, -18.0 + pose.y, &CAP);
    for i in [0.0, 0.5] {
        let up = fract(time / 4.0 + i);
        let x = 7.0 + 8.0 * up + swing(time, 2.6);
        show.art(x, -13.0 - 6.0 * up, &Z);
    }
}

pub fn fishes(show: &mut Show<'_>) {
    let (time, part) = (show.time, show.part());
    let p = colors();
    let has_bite = (5.6..8.4).contains(&time);
    let pull = rise(6.2, 7.0, time) * (1.0 - rise(8.2, 9.0, time));
    let pose = Pose::default()
        .at(-7.0 * part, breath(time))
        .face(if has_bite { Eyes::Wide } else { Eyes::Open }, Mouth::Smile)
        .looks(1.0)
        .right(-3.0 * part, part * (1.0 - 2.0 * pull));
    show.crab(pose);
    let (wrist, palm) = pose.claw(true);
    let tip = (14.0, -15.0 - 3.0 * pull);
    show.line(
        (wrist, palm - 4.0),
        tip,
        crate::ferris::body::ink('t').unwrap_or(p.muted),
    );
    let bob = -1.0 - 9.0 * pull
        + if pull > 0.0 {
            0.0
        } else {
            swing(time, 1.7) * 0.6
        };
    show.line((tip.0, tip.1 + 1.0), (tip.0, bob - 1.0), p.input_border);
    if pull > 0.05 {
        show.art(12.0, bob, &FISH);
    } else {
        show.dot(tip.0, bob, p.red);
        show.dot(tip.0, bob - 1.0, p.strong);
    }
    for x in 9..19 {
        let x = f64::from(x);
        let is_high = swing(time + x * 0.45, 2.8) > 0.0;
        let color = between(p.blue, p.sidebar, if is_high { 0.2 } else { 0.5 });
        show.dot(x, 0.0, color);
    }
}

pub fn drinks(show: &mut Show<'_>) {
    let (time, part) = (show.time, show.part());
    let sip = rise(3.0, 3.8, time) * (1.0 - rise(5.4, 6.2, time));
    let eyes = if sip > 0.6 { Eyes::Shut } else { Eyes::Open };
    let mouth = if time > 6.2 {
        Mouth::Grin
    } else {
        Mouth::Smile
    };
    let eyes = if time > 6.4 && time < 8.0 {
        Eyes::Glad
    } else {
        eyes
    };
    let pose = Pose::default()
        .at(-3.0 * part, breath(time))
        .face(eyes, mouth)
        .right(part * (1.0 - 9.0 * sip), part * (3.0 - sip))
        .shuts(false, true);
    show.crab(pose);
    if part < 0.5 {
        return;
    }
    let (wrist, palm) = pose.claw(true);
    let mug = (wrist - 2.5, palm - 9.0 + 2.0 * sip);
    show.art(mug.0, mug.1, &MUG);
    if sip < 0.1 {
        for i in 0..3 {
            let up = fract(time / 2.2 + f64::from(i) / 3.0);
            let x = mug.0 + 1.0 + f64::from(i) + swing(time + up, 1.9) * 0.8;
            let color = between(colors().secondary, colors().sidebar, up);
            show.dot(x, mug.1 - 1.0 - 4.0 * up, color);
        }
    }
}

pub fn holds_the_plug(show: &mut Show<'_>) {
    let (time, part) = (show.time, show.part());
    let p = colors();
    let turn = fract(time / 3.2);
    let near = rise(0.2, 0.45, turn) * (1.0 - rise(0.6, 0.8, turn));
    let apart = 6.5 - 5.0 * near;
    let is_lit = near > 0.95 && fract(time / 0.3) < 0.5;
    let eyes = if near > 0.9 { Eyes::Wide } else { Eyes::Low };
    let mouth = if near > 0.9 { Mouth::Round } else { Mouth::Sad };
    let pose = Pose::default()
        .face(eyes, mouth)
        .left(part * (8.5 - apart), part * 9.0)
        .right(part * (apart - 8.5), part * 9.0)
        .shuts(true, true);
    show.crab(pose);
    if part < 0.5 {
        return;
    }
    show.line((-18.0, 0.0), (-apart - 4.0, -2.0), p.muted);
    show.line((18.0, 0.0), (apart + 4.0, -2.0), p.muted);
    show.art(-apart - 4.0, -4.0, &PLUG);
    show.art(apart, -4.0, &SOCKET);
    if is_lit {
        for (x, y) in [
            (0.0, -5.0),
            (-1.0, -6.0),
            (1.0, -6.0),
            (0.0, 0.0),
            (-2.0, -4.0),
        ] {
            show.dot(x, y, p.yellow);
        }
    }
}

pub fn seeks_a_signal(show: &mut Show<'_>) {
    let (time, part) = (show.time, show.part());
    let p = colors();
    let tilt = 2.0 * swing(time, 5.0) * part;
    let pose = Pose::default()
        .at(0.0, breath(time))
        .face(Eyes::Open, Mouth::Flat)
        .looks(tilt.round().clamp(-1.0, 1.0))
        .left(0.0, 2.0)
        .right(0.0, 2.0);
    let top = -14.0 + pose.y;
    show.line((0.0, top), (tilt, top - 3.0 * part), p.secondary);
    show.crab(pose);
    let reach = (fract(time / 2.0) * 4.0).floor();
    for ring in 1..=reach as u32 {
        let far = 3.0 * f64::from(ring) - 1.0;
        let color = between(p.blue, p.sidebar, 0.25 * f64::from(ring));
        let tall = f64::from(ring.min(2));
        for side in [-1.0, 1.0] {
            for y in [-tall, 1.0 - tall, 0.0, tall - 1.0, tall] {
                let bend = if y.abs() < tall { 0.0 } else { -1.0 };
                show.dot(tilt + side * (far + 1.0 + bend), top - 4.0 + y, color);
            }
        }
    }
    show.dot(tilt, top - 4.0 * part, p.red);
}
