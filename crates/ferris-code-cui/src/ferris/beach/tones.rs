use crate::look::{Light, light};
use crate::pixels::Shade;

pub struct Tones {
    pub dusk: Shade,
    pub cloud: Shade,
    pub low: Shade,
    pub high: Shade,
    pub glow: Shade,
    pub far: Shade,
    pub near: Shade,
    pub crest: Shade,
    pub foam: Shade,
    pub lit: Shade,
    pub dim: Shade,
    pub wet: Shade,
    pub star: Option<Shade>,
}

const EVENING: Tones = Tones {
    dusk: [92.0, 36.0, 19.0],
    cloud: [128.0, 56.0, 31.0],
    low: [219.0, 84.0, 31.0],
    high: [255.0, 168.0, 66.0],
    glow: [247.0, 107.0, 36.0],
    far: [43.0, 31.0, 31.0],
    near: [19.0, 48.0, 55.0],
    crest: [69.0, 92.0, 92.0],
    foam: [222.0, 201.0, 178.0],
    lit: [117.0, 76.0, 47.0],
    dim: [64.0, 41.0, 28.0],
    wet: [60.0, 40.0, 29.0],
    star: Some([230.0, 190.0, 160.0]),
};

const DAY: Tones = Tones {
    dusk: [251.0, 215.0, 182.0],
    cloud: [255.0, 240.0, 224.0],
    low: [255.0, 178.0, 87.0],
    high: [255.0, 219.0, 133.0],
    glow: [255.0, 184.0, 102.0],
    far: [150.0, 194.0, 196.0],
    near: [112.0, 185.0, 190.0],
    crest: [184.0, 224.0, 224.0],
    foam: [255.0, 255.0, 250.0],
    lit: [245.0, 223.0, 190.0],
    dim: [230.0, 201.0, 163.0],
    wet: [204.0, 178.0, 148.0],
    star: None,
};

pub fn now() -> &'static Tones {
    match light() {
        Light::Dark => &EVENING,
        Light::Light => &DAY,
    }
}
