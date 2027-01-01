use appcui::graphics::Surface;

use crate::desk::Desk;
use crate::ferris::Mood;
use crate::look::{colors, tinted};
use crate::pixels::{Canvas, fract, grain};

pub const WIDTH: u32 = 7;

const TALL: u32 = 2;
const GROUND: f64 = 2.0;
const A_STAY: f64 = 8.0;
const CELLS_A_SECOND: f64 = 4.0;
const A_BEAT: f64 = 0.25;
const A_BLINK: f64 = 0.25;
const BLINKS: f64 = 4.0;
const GESTURES: u32 = 3;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Claws {
    Up,
    Left,
    Right,
    Down,
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct Crab {
    place: f64,
    claws: Claws,
    is_awake: bool,
    hops: bool,
}

impl Claws {
    fn art(self) -> [&'static str; 2] {
        match self {
            Self::Up => ["o.wow.o", ".ooooo."],
            Self::Left => ["o.wow..", ".oooooo"],
            Self::Right => ["..wow.o", "oooooo."],
            Self::Down => ["..wow..", "ooooooo"],
        }
    }
}

pub fn paint(surface: &mut Surface, desk: &Desk, (x, y): (i32, i32), room: u32) {
    if desk.is_behind_a_dialog() {
        return;
    }
    let (mood, since) = desk.ferris.now(desk);
    let crab = if desk.saved.is_still {
        Crab::still(mood)
    } else {
        Crab::at(mood, desk.now(), since, room)
    };
    let p = colors();
    let shell = if mood == Mood::Offline {
        p.muted
    } else {
        p.ferris
    };
    let eye = if crab.is_awake {
        p.strong
    } else {
        tinted(0.56)
    };
    let mut canvas = Canvas::new(WIDTH + room, TALL);
    let ground = GROUND - f64::from(u8::from(crab.hops));
    canvas.art(
        crab.place,
        ground,
        &crab.claws.art(),
        |letter| match letter {
            'o' => Some(shell),
            'w' => Some(eye),
            _ => None,
        },
    );
    canvas.paint(surface, x, y - 1);
}

impl Crab {
    fn still(mood: Mood) -> Self {
        let is_awake = !sleeps(mood);
        Self {
            place: 0.0,
            claws: if is_awake { Claws::Up } else { Claws::Down },
            is_awake,
            hops: false,
        }
    }

    fn at(mood: Mood, now: f64, since: f64, room: u32) -> Self {
        let is_awake = !sleeps(mood);
        let moment = if is_awake { now } else { now - since };
        let stay = (moment / A_STAY).floor();
        let spot = |stay: f64| (grain(stay, 3.0) * f64::from(room)).round();
        let (from, to) = (spot(stay - 1.0), spot(stay));
        let gone = (fract(moment / A_STAY) * A_STAY * CELLS_A_SECOND).floor();
        let far = (to - from).abs();
        let place = from + (to - from).signum() * gone.min(far);
        let beat = (now / A_BEAT) as u32;
        let walks = is_awake && gone < far;
        Self {
            place,
            claws: if walks {
                in_turns(beat, [Claws::Left, Claws::Right])
            } else {
                gesture(mood, stay as u32 % GESTURES, beat)
            },
            is_awake: is_awake && fract(now / BLINKS) * BLINKS >= A_BLINK,
            hops: !walks && matches!(mood, Mood::Happy | Mood::Poked) && beat.is_multiple_of(2),
        }
    }
}

fn sleeps(mood: Mood) -> bool {
    matches!(mood, Mood::Sleeps | Mood::Offline)
}

fn gesture(mood: Mood, turn: u32, beat: u32) -> Claws {
    use Claws::{Down, Left, Right, Up};
    let calm = beat / 2;
    match (mood, turn) {
        (Mood::Works, 0) => in_turns(beat, [Left, Right]),
        (Mood::Works, 1) => in_turns(beat, [Up, Down]),
        (Mood::Works, _) => in_turns(beat, [Left, Left, Down, Right, Right, Down]),
        (Mood::Thinks, 0) => in_turns(calm, [Right, Down]),
        (Mood::Thinks, 1) => in_turns(calm, [Left, Up, Right, Up]),
        (Mood::Thinks, _) => in_turns(calm, [Up, Up, Down]),
        (Mood::Asks, _) => in_turns(beat, [Right, Up]),
        (Mood::Happy | Mood::Poked, _) => in_turns(beat, [Up, Down]),
        (Mood::Rests, _) => in_turns(calm, [Down, Down, Down, Down, Down, Up]),
        (Mood::Hurt | Mood::Offline | Mood::Sleeps, _) => Down,
        (Mood::Idle, 0) => in_turns(calm, [Up, Up, Up, Right]),
        (Mood::Idle, 1) => in_turns(calm, [Up, Up, Down, Up, Up, Left]),
        (Mood::Idle, _) => Up,
    }
}

fn in_turns<const N: usize>(beat: u32, claws: [Claws; N]) -> Claws {
    claws[beat as usize % N]
}
