mod art;

use std::f64::consts::TAU;

use appcui::graphics::Color;

use crate::look::{colors, tinted};
use crate::pixels::{Canvas, fract};

const LEGS: f64 = 3.0;
const FACE: f64 = 3.0;
const ARM: (f64, f64) = (15.5, -10.5);
const EYES: [f64; 2] = [-5.0, 2.0];
const LEG_PLACES: [(f64, f64); 6] = [
    (-7.0, -3.0),
    (-4.0, -2.0),
    (-1.0, -1.0),
    (1.0, 1.0),
    (4.0, 2.0),
    (7.0, 3.0),
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Eyes {
    Open,
    Wide,
    Shut,
    Glad,
    Hurt,
    Low,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mouth {
    Smile,
    Grin,
    Flat,
    Round,
    Sad,
}

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Claw {
    pub x: f64,
    pub y: f64,
    pub is_shut: bool,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Pose {
    pub x: f64,
    pub y: f64,
    pub eyes: Eyes,
    pub mouth: Mouth,
    pub gaze: f64,
    pub left: Claw,
    pub right: Claw,
    pub stride: Option<f64>,
}

impl Default for Pose {
    fn default() -> Self {
        Self {
            x: 0.0,
            y: 0.0,
            eyes: Eyes::Open,
            mouth: Mouth::Smile,
            gaze: 0.0,
            left: Claw::default(),
            right: Claw::default(),
            stride: None,
        }
    }
}

impl Pose {
    pub fn at(mut self, x: f64, y: f64) -> Self {
        (self.x, self.y) = (x, y);
        self
    }

    pub fn face(mut self, eyes: Eyes, mouth: Mouth) -> Self {
        (self.eyes, self.mouth) = (eyes, mouth);
        self
    }

    pub fn looks(mut self, gaze: f64) -> Self {
        self.gaze = gaze;
        self
    }

    pub fn left(mut self, x: f64, y: f64) -> Self {
        (self.left.x, self.left.y) = (x, y);
        self
    }

    pub fn right(mut self, x: f64, y: f64) -> Self {
        (self.right.x, self.right.y) = (x, y);
        self
    }

    pub fn shuts(mut self, left: bool, right: bool) -> Self {
        (self.left.is_shut, self.right.is_shut) = (left, right);
        self
    }

    pub fn strides(mut self, stride: f64) -> Self {
        self.stride = Some(stride);
        self
    }

    pub fn claw(&self, is_right: bool) -> (f64, f64) {
        let (side, claw) = if is_right {
            (1.0, self.right)
        } else {
            (-1.0, self.left)
        };
        (self.x + side * ARM.0 + claw.x, self.y + ARM.1 + claw.y)
    }
}

pub fn draw(canvas: &mut Canvas, (x, ground): (f64, f64), pose: &Pose) {
    let (x, y) = ((x + pose.x).round(), (ground + pose.y).round());
    let in_the_air = pose.y < -LEGS;
    let feet = if in_the_air { y } else { ground.round() };
    let belly = y - LEGS;
    let shades = [tinted(0.78), tinted(0.56)];
    for (place, (from, out)) in (0..).zip(LEG_PLACES) {
        let turn = f64::from(place) * 0.67 + if place > 2 { 0.5 } else { 0.0 };
        let lift = pose.stride.map_or(0.0, |stride| {
            1.7 * (fract(stride + turn) * TAU).sin().max(0.0)
        });
        let far = usize::from((2..4).contains(&place));
        let foot = (x + from + out, feet - lift);
        canvas.line((x + from, belly - 1.0), foot, shades[far]);
    }
    for is_right in [false, true] {
        let side = if is_right { 1.0 } else { -1.0 };
        let (wrist, palm) = pose.claw(is_right);
        let wrist = x + wrist - pose.x.round();
        let palm = y + palm - pose.y.round();
        for thick in [0.0, 1.0] {
            let from = (x + side * 9.0 - 0.5, belly - 5.0 + thick);
            canvas.line(from, (wrist - 0.5, palm + thick), shades[0]);
        }
        let art = art::claw(is_right, if is_right { pose.right } else { pose.left });
        let (wide, tall) = art::size(art);
        canvas.art(wrist - wide / 2.0, palm - tall + 1.0, art, ink);
    }
    let (wide, tall) = art::size(art::SHELL);
    let top = belly - tall;
    canvas.art(x - wide / 2.0, top, art::SHELL, ink);
    for place in EYES {
        let place = x + place + pose.gaze;
        canvas.art(place, top + FACE, art::eye(pose.eyes), ink);
    }
    let mouth = x - 2.0 + (pose.gaze * 0.5).round();
    canvas.art(mouth, top + FACE + 4.0, art::mouth(pose.mouth), ink);
}

pub fn ink(letter: char) -> Option<Color> {
    let p = colors();
    Some(match letter {
        'o' => p.ferris,
        'l' => tinted(1.25),
        'd' => tinted(0.78),
        'D' => tinted(0.56),
        'k' => Color::RGB(20, 16, 14),
        'w' => Color::RGB(255, 255, 255),
        'g' => p.green,
        'b' => p.blue,
        'y' => p.yellow,
        'r' => p.red,
        'p' => p.function,
        's' => p.muted,
        'S' => p.input_border,
        't' => Color::RGB(150, 98, 60),
        _ => return None,
    })
}
