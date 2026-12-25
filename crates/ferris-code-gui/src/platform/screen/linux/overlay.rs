use eframe::egui::{Pos2, Rect};
use x11rb::NONE;
use x11rb::connection::Connection;
use x11rb::protocol::shape::{ConnectionExt as _, SK, SO};
use x11rb::protocol::xproto::{
    ClipOrdering, ConfigureWindowAux, ConnectionExt as _, MapState, Rectangle, StackMode, Window,
};

use crate::platform::screen::linux::session::{Session, session};

const LOOK_AGAIN: u8 = 32;

#[derive(Debug, Default)]
pub struct Overlay {
    window: Window,
    parts: Vec<Rect>,
    tick: u8,
}

fn part(area: &Rect) -> Rectangle {
    let (from, size) = (area.min.floor(), area.size().ceil());
    Rectangle {
        x: from.x as i16,
        y: from.y as i16,
        width: size.x as u16,
        height: size.y as u16,
    }
}

impl Session {
    fn change(&self, window: Window, change: &ConfigureWindowAux) -> bool {
        let Ok(sent) = self.wire.configure_window(window, change) else {
            return false;
        };
        sent.ignore_error();
        self.wire.flush().is_ok()
    }

    fn catch_only_at(&self, window: Window, parts: &[Rect]) {
        let parts: Vec<_> = parts.iter().map(part).collect();
        let (set, input, any) = (SO::SET, SK::INPUT, ClipOrdering::UNSORTED);
        let sent = self
            .wire
            .shape_rectangles(set, input, any, window, 0, 0, &parts);
        if let Ok(sent) = sent {
            sent.ignore_error();
        }
        let _ = self.wire.flush();
    }

    fn is_managed(&self, window: Window) -> bool {
        let asked = self.wire.get_window_attributes(window);
        let known = asked.ok().and_then(|asked| asked.reply().ok());
        known.is_some_and(|known| known.map_state == MapState::VIEWABLE && !known.override_redirect)
    }
}

impl Overlay {
    pub fn keep(&mut self, title: &str) {
        self.tick = self.tick.wrapping_add(1);
        let Some(session) = session() else {
            return;
        };
        if self.window != NONE && !self.tick.is_multiple_of(LOOK_AGAIN) {
            return;
        }
        let windows = session.stacked_windows();
        if let Some(at) = windows.iter().position(|window| *window == self.window) {
            let mut above = windows[at + 1..].iter();
            if above.any(|window| session.is_managed(*window)) {
                let first = ConfigureWindowAux::new().stack_mode(StackMode::ABOVE);
                session.change(self.window, &first);
            }
            return;
        }
        let mut from_top = windows.iter().rev();
        let ours = from_top.find(|window| session.is_ours(**window, title));
        self.window = ours.copied().unwrap_or(NONE);
        if self.window != NONE {
            session.catch_only_at(self.window, &self.parts);
        }
    }

    pub fn catch_at(&mut self, parts: &[Rect]) {
        if parts == self.parts {
            return;
        }
        self.parts = parts.to_vec();
        if let Some(session) = session().filter(|_| self.window != NONE) {
            session.catch_only_at(self.window, &self.parts);
        }
    }

    pub fn move_to(&self, px: Pos2) -> bool {
        let place = ConfigureWindowAux::new().x(px.x as i32).y(px.y as i32);
        self.window != NONE && session().is_some_and(|session| session.change(self.window, &place))
    }

    pub fn is_on_top_at(&self, _: Pos2) -> bool {
        false
    }

    pub fn click_through(&mut self, _: bool) -> bool {
        self.window != NONE
    }
}
