use eframe::egui::{Pos2, vec2};

use crate::mascot;
use crate::mascot::desktop_pet::pet::{Mode, Pet, Press, stage_in_window};
use crate::state::popups::notices::Notice;

const DRAG_START: f32 = 6.0;
const DOUBLE_CLICK: f64 = 0.5;

impl Pet {
    pub(super) fn on_bubble(&self, cursor: Pos2, ppp: f32) -> bool {
        let at = Pos2::ZERO + (cursor - self.pos) / ppp + stage_in_window();
        self.bubble.is_some_and(|bubble| bubble.contains(at))
    }

    pub(super) fn touches(&self, cursor: Pos2, ppp: f32) -> bool {
        self.body(ppp).contains(cursor) || self.on_bubble(cursor, ppp)
    }

    pub(super) fn feel(&mut self, cursor: Option<Pos2>, ppp: f32) {
        let moved = cursor != self.cursor;
        self.cursor = cursor;
        let over = cursor.is_some_and(|c| self.touches(c, ppp));
        self.hover = over && (self.hover || moved);
    }

    pub(super) fn catches(&self, cursor: Option<Pos2>) -> bool {
        self.passthrough == Some(false) && cursor.is_some_and(|c| self.overlay.is_on_top_at(c))
    }

    pub(super) fn input(
        &mut self,
        cursor: Option<Pos2>,
        pressed: bool,
        down: bool,
        dt: f32,
        ppp: f32,
        now: f64,
    ) -> bool {
        let Some(c) = cursor else {
            return false;
        };
        match self.press {
            None if pressed && self.hover => {
                self.press = Some(Press {
                    at: c,
                    grab: c - self.pos,
                    dragging: false,
                    os_seen: false,
                });
            }
            Some(mut press) if down => {
                if !press.dragging && (c - press.at).length() > DRAG_START * ppp {
                    press.dragging = true;
                    self.set(Mode::Held, now, 0.0);
                }
                if press.dragging {
                    let to = c - press.grab;
                    if dt > 0.0 {
                        self.vel = self.vel * 0.6 + (to - self.pos) / dt * 0.4;
                    }
                    self.pos = to;
                }
                self.press = Some(press);
            }
            Some(press) => {
                self.press = None;
                if press.dragging {
                    let max = 1800.0 * ppp;
                    self.vel = vec2(self.vel.x.clamp(-max, max), self.vel.y.clamp(-max, max));
                    self.set(Mode::Fall, now, 0.0);
                } else {
                    return true;
                }
            }
            None => {}
        }
        false
    }

    pub(super) fn clicked(&mut self, news: Option<&Notice>, on_bubble: bool, now: f64) {
        let twice = |before: f64| now - before <= DOUBLE_CLICK;
        if !on_bubble && !self.poked.take().is_some_and(twice) {
            self.poked = Some(now);
            if news.is_none() && self.mode != Mode::Fall {
                self.set(Mode::Party, now, mascot::CELEBRATION);
            }
            return;
        }
        match news {
            Some(notice) => self.notices.lock().open(notice.session),
            None => self.open = true,
        }
    }
}
