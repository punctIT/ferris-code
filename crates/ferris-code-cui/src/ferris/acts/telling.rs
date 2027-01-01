use crate::ferris::acts::idle::breath;
use crate::ferris::body::{Eyes, Mouth, Pose};
use crate::ferris::show::Show;
use crate::look::{between, colors};
use crate::pixels::{fract, swing};

const QUESTION: [&str; 5] = ["yyy", "..y", ".yy", "...", ".y."];
const BELL: [&str; 6] = ["..y..", ".yyy.", ".yyy.", ".yyy.", "yyyyy", "..w.."];
const HEART: [&str; 4] = ["rr.rr", "rrrrr", ".rrr.", "..r.."];

pub fn raises_a_claw(show: &mut Show<'_>) {
    let (time, part) = (show.time, show.part());
    let wave = swing(time, 1.6);
    let pose = Pose::default()
        .at(0.0, breath(time))
        .face(Eyes::Open, Mouth::Round)
        .right(part * (wave - 1.0), part * -4.0);
    show.crab(pose);
    show.art(-1.5, -20.0 + swing(time, 2.0).round().max(0.0), &QUESTION);
}

pub fn hops(show: &mut Show<'_>) {
    let time = show.time;
    let along = (fract(time / 1.8) * 1.8 / 0.7).min(1.0);
    let height = 4.0 * along * (1.0 - along);
    let arms = 1.0 - height;
    let pose = Pose::default()
        .at(0.0, -4.5 * height)
        .face(Eyes::Wide, Mouth::Round)
        .left(0.0, arms)
        .right(0.0, arms);
    show.crab(pose);
}

pub fn rings(show: &mut Show<'_>) {
    let (time, part) = (show.time, show.part());
    let is_loud = fract(time / 2.4) < 0.6;
    let swings = if is_loud { swing(time, 0.45) } else { 0.0 };
    let pose = Pose::default()
        .at(-4.0 * part, 0.0)
        .face(Eyes::Open, Mouth::Smile)
        .looks(if is_loud { 1.0 } else { 0.0 })
        .right(swings, -part)
        .shuts(false, true);
    show.crab(pose);
    if part < 0.6 {
        return;
    }
    let (wrist, palm) = pose.claw(true);
    let x = wrist - 2.5 + swings.round();
    show.art(x, palm - 10.0, &BELL);
    if is_loud {
        let color = between(colors().yellow, colors().sidebar, 0.35);
        for (dx, dy) in [(6.0, 0.0), (7.0, 1.0), (7.0, 2.0), (6.0, 3.0)] {
            let far = 1.0 + (fract(time / 0.45) * 2.0).round();
            show.dot(x + dx + far - 1.0, palm - 9.0 + dy, color);
            show.dot(x + 4.0 - dx - far + 1.0, palm - 9.0 + dy, color);
        }
    }
}

pub fn loves(show: &mut Show<'_>) {
    let time = show.time;
    let along = fract(time / 0.8);
    let height = 4.0 * along * (1.0 - along);
    let pose = Pose::default()
        .at(0.0, -2.0 * height)
        .face(Eyes::Glad, Mouth::Grin)
        .left(0.0, -2.0 - swing(time, 0.8))
        .right(0.0, -2.0 + swing(time, 0.8));
    show.crab(pose);
    for (i, x) in [(0.0, -12.0), (0.4, 7.0), (0.7, -2.0)] {
        let up = fract(time / 1.6 + i);
        show.art(x + swing(time + i, 1.1), -15.0 - 6.0 * up, &HEART);
    }
}
