use crate::ferris::AN_ACT;
use crate::ferris::body::{Eyes, Mouth, Pose};
use crate::ferris::show::Show;
use crate::pixels::{fract, swing};

const BALL: [&str; 4] = [".ww.", "rwwb", "rwwb", ".ww."];

pub fn breath(time: f64) -> f64 {
    if swing(time, 3.4) > 0.2 { -1.0 } else { 0.0 }
}

pub fn looks(show: &mut Show<'_>) {
    let time = show.time;
    let gaze = [0.0, -1.0, -1.0, 0.0, 1.0, 1.0, 0.0][(time / 1.5) as usize % 7];
    let sway = swing(time, 3.4);
    let pose = Pose::default().at(0.0, breath(time)).looks(gaze);
    show.crab(pose.left(0.0, sway).right(0.0, -sway));
}

pub fn strolls(show: &mut Show<'_>) {
    let time = show.time;
    let x = show.room * swing(time, AN_ACT);
    let gaze = swing(time + AN_ACT / 4.0, AN_ACT).signum();
    let bounce = swing(time, 0.7);
    let pose = Pose::default().at(x, 0.0).looks(gaze).strides(time * 1.4);
    show.crab(pose.left(0.0, bounce).right(0.0, -bounce));
}

pub fn juggles(show: &mut Show<'_>) {
    let (time, part) = (show.time, show.part());
    let throw = time / 1.5;
    let (along, is_back) = (fract(throw), throw as u64 % 2 == 1);
    let from_left = if is_back { 1.0 - along } else { along };
    let x = -14.0 + 28.0 * from_left;
    let height = 4.0 * along * (1.0 - along);
    let lift = |near: bool| if near && along < 0.2 { -2.0 } else { 1.0 };
    let pose = Pose::default()
        .face(Eyes::Open, Mouth::Grin)
        .looks((x / 7.0).round().clamp(-1.0, 1.0));
    show.crab(
        pose.left(0.0, part * lift(!is_back))
            .right(0.0, part * lift(is_back)),
    );
    if part > 0.6 {
        show.art(x - 2.0, -15.0 - 5.0 * height, &BALL);
    }
}

pub fn greets(show: &mut Show<'_>) {
    let (time, part) = (show.time, show.part());
    let wave = swing(time, 0.9);
    let pose = Pose::default()
        .at(-2.0 * part, breath(time))
        .face(Eyes::Glad, Mouth::Grin)
        .right(part * 1.6 * wave, part * -4.0);
    show.crab(pose.shuts(false, wave > 0.4));
}
