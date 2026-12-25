use eframe::egui::{Rect, pos2, vec2};
use x11rb::protocol::xproto::{ConnectionExt as _, Window};

use crate::platform::screen::linux::session::{Session, session};

const EVERY_DESKTOP: u32 = u32::MAX;
const DEEP_ENOUGH_TO_SEE_THROUGH: u8 = 32;

struct Seen {
    bounds: Rect,
    depth: u8,
}

impl Session {
    fn look_at(&self, window: Window) -> Option<Seen> {
        let shape = self.wire.get_geometry(window).ok()?;
        let corner = self
            .wire
            .translate_coordinates(window, self.root, 0, 0)
            .ok()?;
        let (shape, corner) = (shape.reply().ok()?, corner.reply().ok()?);
        Some(Seen {
            bounds: Rect::from_min_size(
                pos2(f32::from(corner.dst_x), f32::from(corner.dst_y)),
                vec2(f32::from(shape.width), f32::from(shape.height)),
            ),
            depth: shape.depth,
        })
    }

    fn is_away(&self, window: Window) -> bool {
        let states = self.numbers(window, self.atoms._NET_WM_STATE);
        let desktop = self.number(window, self.atoms._NET_WM_DESKTOP);
        let shown = self.number(self.root, self.atoms._NET_CURRENT_DESKTOP);
        states.contains(&self.atoms._NET_WM_STATE_HIDDEN)
            || desktop.is_some_and(|desktop| desktop != EVERY_DESKTOP && Some(desktop) != shown)
    }

    fn hides(&self, window: Window, below: Rect) -> bool {
        let faint = self.number(window, self.atoms._NET_WM_WINDOW_OPACITY);
        if self.is_away(window) || faint.is_some_and(|opacity| opacity != u32::MAX) {
            return false;
        }
        let Some(seen) = self.look_at(window) else {
            return false;
        };
        if seen.depth < DEEP_ENOUGH_TO_SEE_THROUGH {
            return seen.bounds.contains_rect(below);
        }
        let solid = self.numbers(window, self.atoms._NET_WM_OPAQUE_REGION);
        let covers = |part: &[u32; 4]| {
            let [left, top, width, height] = part.map(|side| side as f32);
            let corner = seen.bounds.min + vec2(left, top);
            Rect::from_min_size(corner, vec2(width, height)).contains_rect(below)
        };
        solid.as_chunks().0.iter().any(covers)
    }
}

pub fn is_covered(title: &str) -> bool {
    let Some(session) = session() else {
        return false;
    };
    let shown = session.numbers(session.root, session.atoms._NET_CLIENT_LIST_STACKING);
    let Some(at) = shown.iter().position(|w| session.is_ours(*w, title)) else {
        return false;
    };
    if session.is_away(shown[at]) {
        return true;
    }
    let Some(ours) = session.look_at(shown[at]) else {
        return false;
    };
    let mut above = shown[at + 1..].iter();
    above.any(|window| session.hides(*window, ours.bounds))
}
