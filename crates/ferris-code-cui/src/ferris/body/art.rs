use crate::ferris::body::{Claw, Eyes, Mouth};

pub type Art = &'static [&'static str];

pub const SHELL: Art = &[
    "......o..o..o..o......",
    "...o.oooooooooooo.o...",
    "....oolllllloooooo....",
    "..ooolloooooooooooo...",
    "..oooooooooooooooooo..",
    ".oooooooooooooooooooo.",
    ".oooooooooooooooooooo.",
    "oooooooooooooooooooooo",
    ".oooooooooooooooooood.",
    "..ddoooooooooooooddd..",
    "....DDdddddddddDD.....",
];
const LEFT_CLAW: Art = &[
    "oo...oo", "ooo..oo", "oooo.oo", "ooooooo", ".ooooo.", "..ddd..",
];
const RIGHT_CLAW: Art = &[
    "oo...oo", "oo..ooo", "oo.oooo", "ooooooo", ".ooooo.", "..ddd..",
];
const SHUT_CLAW: Art = &[
    "..o.o..", ".oo.oo.", ".oo.oo.", ".ooooo.", ".ooooo.", "..ddd..",
];

pub fn claw(is_right: bool, claw: Claw) -> Art {
    match (is_right, claw.is_shut) {
        (_, true) => SHUT_CLAW,
        (false, false) => LEFT_CLAW,
        (true, false) => RIGHT_CLAW,
    }
}

pub fn size(art: Art) -> (f64, f64) {
    let wide = art.first().map_or(0, |row| row.len());
    (wide as f64, art.len() as f64)
}

pub fn eye(eyes: Eyes) -> Art {
    match eyes {
        Eyes::Open => &["...", "wkk", "kkk", "kkk"],
        Eyes::Wide => &["wkk", "kkk", "kkk", "kkk"],
        Eyes::Shut => &["...", "...", "kkk"],
        Eyes::Glad => &["...", ".k.", "k.k"],
        Eyes::Hurt => &["...", "k.k", ".k.", "k.k"],
        Eyes::Low => &["...", "...", "wkk", "kkk"],
    }
}

pub fn mouth(mouth: Mouth) -> Art {
    match mouth {
        Mouth::Smile => &["k..k", ".kk."],
        Mouth::Grin => &["kkkk", ".rr."],
        Mouth::Flat => &["....", ".kk."],
        Mouth::Round => &[".kk.", ".kk."],
        Mouth::Sad => &[".kk.", "k..k"],
    }
}
