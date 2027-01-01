use crate::ferris::body::{Eyes, Mouth, Pose};
use crate::ferris::show::Show;
use crate::look::{between, colors};
use crate::pixels::{fract, grain, rise, swing};

const LAPTOP: [&str; 7] = [
    "sssssssssssss",
    "sSSSSSSSSSSSs",
    "sSSSSSoSSSSSs",
    "sSSSSoooSSSSs",
    "sSSSSSSSSSSSs",
    "sssssssssssss",
    "wwwwwwwwwwwww",
];
const ANVIL: [&str; 4] = ["SSSSSSS", "SSSSSS.", "..SSS..", ".SSSSS."];
const HEAD: [&str; 3] = ["sssss", "swsss", "sssss"];
const BLOCK: [&str; 3] = ["llll", "oooo", "oooo"];
const LENS: [&str; 7] = [
    "..bbb..", ".bwwwb.", "bwwkkwb", "bwkkkwb", "bwkkkwb", ".bwwwb.", "..bbb..",
];

pub fn types(show: &mut Show<'_>) {
    let (time, part) = (show.time, show.part());
    let p = colors();
    let x = -7.0 * part;
    let is_left = ((time * 5.0) as u64).is_multiple_of(2);
    let press = |down: bool| part * if down { 7.5 } else { 6.0 };
    let pose = Pose::default()
        .at(x, 0.0)
        .face(Eyes::Low, Mouth::Smile)
        .left(5.0 * part, press(is_left))
        .right(-5.0 * part, press(!is_left));
    show.crab(pose);
    show.art(x - 6.5, -6.0 + (1.0 - part) * 7.0, &LAPTOP);
    if part < 0.9 {
        return;
    }
    let inks = [p.blue, p.green, p.function, p.yellow, p.accent_text];
    let written = time * 5.0;
    let line = (written / 9.0).floor();
    for row in 0..5 {
        let place = line - f64::from(row);
        if place < 0.0 {
            break;
        }
        let long = 4.0 + (grain(place, 1.0) * 6.0).round();
        let long = if row == 0 {
            long.min(written - line * 9.0)
        } else {
            long
        };
        let start = 8.0 + (grain(place, 2.0) * 3.0).floor();
        let ink = inks[(grain(place, 3.0) * inks.len() as f64) as usize % inks.len()];
        let color = between(ink, p.sidebar, 0.17 * f64::from(row));
        let y = -5.0 - 3.0 * f64::from(row);
        show.line((start, y), (start + long - 1.0, y), color);
    }
}

pub fn hammers(show: &mut Show<'_>) {
    let (time, part) = (show.time, show.part());
    let p = colors();
    let beat = fract(time / 1.4);
    let raised = rise(0.05, 0.5, beat) * (1.0 - rise(0.58, 0.68, beat));
    let x = -6.0 * part;
    let hot = between(p.yellow, p.red, rise(0.68, 1.0, beat));
    show.art(8.0, -4.0 + 5.0 * (1.0 - part), &ANVIL);
    if part > 0.9 {
        show.line((9.0, -5.0), (13.0, -5.0), hot);
    }
    let is_struck = beat > 0.64 && beat < 0.8;
    let eyes = if is_struck { Eyes::Shut } else { Eyes::Open };
    let pose = Pose::default()
        .at(x, 0.0)
        .face(eyes, Mouth::Flat)
        .looks(1.0)
        .right(-part, part * (4.0 - 5.0 * raised));
    show.crab(pose);
    let (wrist, palm) = pose.claw(true);
    let head = (wrist + 1.0, palm - 7.0 * raised - 2.0 * (1.0 - raised));
    if part > 0.6 {
        show.line((wrist, palm - 4.0), (head.0 + 2.0, head.1), p.disabled);
        show.art(head.0, head.1 - 1.0, &HEAD);
    }
    if is_struck && part > 0.9 {
        let far = (beat - 0.64) * 40.0;
        for (dx, dy) in [
            (-1.0, -0.5),
            (-0.6, -1.0),
            (0.2, -1.1),
            (0.9, -0.8),
            (1.2, -0.2),
        ] {
            show.dot(11.0 + dx * far, -6.0 + dy * far, p.yellow);
        }
    }
}

pub fn searches(show: &mut Show<'_>) {
    let (time, part) = (show.time, show.part());
    let x = 5.0 * swing(time, 5.0) * part;
    let pose = Pose::default()
        .at(-2.0 * part, 0.0)
        .face(Eyes::Open, Mouth::Flat)
        .looks((x / 3.0).round().clamp(-1.0, 1.0))
        .right(part * (x - 5.0), 5.0 * part)
        .shuts(false, true);
    show.crab(pose);
    if part > 0.5 {
        let (wrist, palm) = pose.claw(true);
        let lens = (wrist - 8.0, palm - 9.0);
        show.line(
            (wrist, palm - 4.0),
            (lens.0 + 6.0, lens.1 + 5.0),
            colors().muted,
        );
        show.art(lens.0, lens.1, &LENS);
    }
}

pub fn stacks(show: &mut Show<'_>) {
    let (time, part) = (show.time, show.part());
    let p = colors();
    let inks = [p.blue, p.yellow, p.green, p.function, p.red, p.accent_text];
    let (turn, along) = ((time / 1.5) as usize, fract(time / 1.5));
    let place = |i: usize| (8.0 + 5.0 * (i % 2) as f64, -3.0 - 4.0 * (i / 2) as f64);
    let shines = turn >= inks.len();
    for (i, ink) in inks.into_iter().enumerate().take(turn.min(inks.len())) {
        let light = if shines {
            0.35 + 0.35 * swing(time, 0.8)
        } else {
            0.0
        };
        block(show, place(i), between(ink, p.strong, light));
    }
    let lift = rise(0.0, 0.5, along) * (1.0 - rise(0.85, 1.0, along));
    let pose = Pose::default().at(-7.0 * part, 0.0).looks(1.0);
    let pose = if shines {
        pose.face(Eyes::Glad, Mouth::Grin)
            .left(0.0, -3.0 * part)
            .right(0.0, -3.0 * part)
    } else {
        pose.face(Eyes::Open, Mouth::Smile)
            .right(0.0, 3.0 - 6.0 * lift)
    };
    show.crab(pose);
    if !shines && part > 0.5 {
        let (wrist, palm) = pose.claw(true);
        let (x, y) = place(turn);
        let gone = rise(0.55, 0.9, along);
        let from = (wrist - 1.0, palm - 8.0);
        let at = (
            from.0 + (x - from.0) * gone,
            from.1 + (y - from.1) * gone * gone,
        );
        block(show, at, inks[turn]);
    }
}

fn block(show: &mut Show<'_>, (x, y): (f64, f64), color: appcui::graphics::Color) {
    let light = between(color, colors().strong, 0.35);
    show.painted(x, y, &BLOCK, |letter| {
        Some(if letter == 'l' { light } else { color })
    });
}
