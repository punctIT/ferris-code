mod everyday;
mod festive;
mod kit;
mod signal;
mod tools;
mod toys;

use glam::{Vec3, vec3};

use crate::mascot::animation::pose::PropKind;
use crate::mascot::model::props::everyday::{book, bulb, gamepad, headphones, laptop, mug};
use crate::mascot::model::props::festive::{flag, horn, horn_tip, party_hat, placard, surprise};
use crate::mascot::model::props::signal::{antenna, plug, router, socket, tin_can};
use crate::mascot::model::props::tools::{bell, gear, sign, wooden_crate, wrench};
use crate::mascot::model::props::toys::{
    balloon, cape, nightcap, popper, shades, skateboard, trophy,
};

pub use kit::Kit;

pub const CRATE_HALF: f32 = 0.2;

pub fn build(kit: &mut Kit<'_>, kind: PropKind) {
    match kind {
        PropKind::Laptop => laptop(kit),
        PropKind::Gamepad { left, right } => gamepad(kit, left, right),
        PropKind::Mug => mug(kit),
        PropKind::Headphones => headphones(kit),
        PropKind::Book { flip } => book(kit, flip),
        PropKind::Bulb { lit } => bulb(kit, lit),
        PropKind::Crate => wooden_crate(kit),
        PropKind::Gear { teeth, radius } => gear(kit, teeth, radius),
        PropKind::Wrench { to } => wrench(kit, to),
        PropKind::Sign => sign(kit),
        PropKind::Bell { swing } => bell(kit, swing),
        PropKind::Trophy => trophy(kit),
        PropKind::Shades => shades(kit),
        PropKind::Popper => popper(kit),
        PropKind::Nightcap { sway } => nightcap(kit, sway),
        PropKind::Skateboard { spin } => skateboard(kit, spin),
        PropKind::Balloon { hue, sway } => balloon(kit, hue, sway),
        PropKind::Cape { flutter } => cape(kit, flutter),
        PropKind::Plug { sway } => plug(kit, sway),
        PropKind::Socket { sway } => socket(kit, sway),
        PropKind::Antenna { lit } => antenna(kit, lit),
        PropKind::Router { up, blink } => router(kit, up, blink),
        PropKind::TinCan { sway } => tin_can(kit, sway),
        PropKind::Placard => placard(kit),
        PropKind::Flag { wave, lag } => flag(kit, wave, lag),
        PropKind::PartyHat => party_hat(kit),
        PropKind::Horn { out, tremble } => horn(kit, out, tremble),
        PropKind::Surprise { lid, up, lean } => surprise(kit, lid, up, lean),
    }
}

pub fn focus(kind: PropKind) -> Vec3 {
    match kind {
        PropKind::Laptop => vec3(0.0, 0.5, 0.1),
        PropKind::Gamepad { .. } => vec3(0.0, 0.2, 0.0),
        PropKind::Mug => vec3(0.0, 0.2, 0.0),
        PropKind::Bell { .. } => vec3(0.0, 0.32, 0.0),
        PropKind::Trophy => vec3(0.0, 0.42, 0.0),
        PropKind::Popper => vec3(0.0, 0.4, 0.0),
        PropKind::Shades => vec3(0.24, 0.06, 0.05),
        PropKind::Placard => vec3(0.0, 0.62, 0.0),
        PropKind::Horn { out, .. } => horn_tip(out),
        PropKind::Surprise { .. } => vec3(0.0, 1.05, 0.0),
        _ => Vec3::ZERO,
    }
}
