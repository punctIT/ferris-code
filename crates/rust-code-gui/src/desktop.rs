use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use eframe::egui::{
    Context, CursorIcon, Id, Pos2, Rect, Ui, Vec2, ViewportBuilder, ViewportClass, ViewportCommand,
    ViewportId, pos2, vec2,
};

use crate::mascot::{self, MascotState};
use crate::{os, pace};

const TITLE: &str = "Ferris";
const BOX: Vec2 = vec2(112.0, 56.0);
const WALK_SPEED: f32 = 58.0;
const GRAVITY: f32 = 2600.0;
const DRAG_START: f32 = 6.0;
const ENTRANCE_DROP: f32 = 220.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Mode {
    Walk,
    Rest,
    Nap,
    Party,
    Held,
    Fall,
}

#[derive(Clone, Copy, Debug)]
struct Press {
    at: Pos2,
    grab: Vec2,
    dragging: bool,
    os_seen: bool,
}

#[derive(Clone, Copy)]
struct Pet {
    pos: Pos2,
    vel: Vec2,
    mode: Mode,
    since: f64,
    until: f64,
    right: bool,
    seed: u32,
    last: Option<f64>,
    press: Option<Press>,
    was_down: bool,
    hover: bool,
    passthrough: Option<bool>,
    sent: Option<Pos2>,
    placed: bool,
    open: bool,
    naps: bool,
    still: bool,
    overlay: os::Overlay,
}

pub struct DesktopFerris {
    pet: Arc<Mutex<Pet>>,
    spawned_at: Option<Pos2>,
}

fn lock(pet: &Mutex<Pet>) -> MutexGuard<'_, Pet> {
    pet.lock().unwrap_or_else(PoisonError::into_inner)
}

fn viewport_id() -> ViewportId {
    ViewportId::from_hash_of("rust-code-desktop-ferris")
}

fn stage_of_box() -> Rect {
    mascot::stage_rect(Rect::from_min_size(Pos2::ZERO, BOX))
}

fn window_size() -> Vec2 {
    stage_of_box().size()
}

fn box_in_window() -> Rect {
    Rect::from_min_size(Pos2::ZERO - stage_of_box().min.to_vec2(), BOX)
}

fn body_in_window() -> Rect {
    let b = box_in_window();
    Rect::from_min_max(
        pos2(b.left() + 0.06 * b.width(), b.top() - 0.12 * b.height()),
        pos2(b.right() - 0.06 * b.width(), b.bottom() + 0.05 * b.height()),
    )
}

impl Default for DesktopFerris {
    fn default() -> Self {
        Self {
            pet: Arc::new(Mutex::new(Pet {
                pos: Pos2::ZERO,
                vel: Vec2::ZERO,
                mode: Mode::Rest,
                since: 0.0,
                until: 0.0,
                right: false,
                seed: 0x9E37_79B9,
                last: None,
                press: None,
                was_down: false,
                hover: false,
                passthrough: None,
                sent: None,
                placed: false,
                open: false,
                naps: true,
                still: false,
                overlay: os::Overlay::default(),
            })),
            spawned_at: None,
        }
    }
}

impl DesktopFerris {
    pub fn show(&mut self, ctx: &Context, naps: bool, still: bool) {
        let ppp = ctx.pixels_per_point();
        let start = {
            let mut pet = lock(&self.pet);
            pet.naps = naps;
            pet.still = still;
            if !pet.placed {
                pet.enter(ctx, ppp);
            }
            *self.spawned_at.get_or_insert(pet.pos / ppp)
        };
        let pet = self.pet.clone();
        ctx.show_viewport_deferred(viewport_id(), builder(start), move |ui, class| {
            if class != ViewportClass::EmbeddedWindow {
                lock(&pet).frame(ui);
            }
        });
    }

    pub fn hide(&mut self) {
        if self.spawned_at.take().is_some() {
            let mut pet = lock(&self.pet);
            pet.press = None;
            pet.passthrough = None;
            pet.sent = None;
            pet.last = None;
            pet.overlay = os::Overlay::default();
            if matches!(pet.mode, Mode::Held | Mode::Fall) {
                pet.mode = Mode::Fall;
            }
        }
    }

    pub fn is_shown(&self) -> bool {
        self.spawned_at.is_some()
    }

    pub fn take_open_request(&self) -> bool {
        std::mem::take(&mut lock(&self.pet).open)
    }
}

fn builder(start: Pos2) -> ViewportBuilder {
    ViewportBuilder::default()
        .with_title(TITLE)
        .with_inner_size(window_size())
        .with_position(start)
        .with_decorations(false)
        .with_transparent(true)
        .with_resizable(false)
        .with_always_on_top()
        .with_taskbar(false)
        .with_active(false)
        .with_mouse_passthrough(!cfg!(windows))
}

impl Pet {
    fn rand(&mut self) -> f32 {
        let mut x = self.seed;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.seed = x;
        (x >> 8) as f32 / (1u32 << 24) as f32
    }

    fn set(&mut self, mode: Mode, now: f64, secs: f32) {
        self.mode = mode;
        self.since = now;
        self.until = now + f64::from(secs);
    }

    fn area(ctx: &Context, ppp: f32) -> Rect {
        let monitor = ctx.input(|i| i.viewport().monitor_size).map(|s| s * ppp);
        os::work_area(monitor)
    }

    fn enter(&mut self, ctx: &Context, ppp: f32) {
        let area = Self::area(ctx, ppp);
        let size = window_size() * ppp;
        let now = ctx.input(|i| i.time);
        self.seed ^= (now * 1000.0) as u32 | 1;
        self.pos = pos2(
            area.right() - size.x - 96.0 * ppp,
            area.bottom() - size.y - ENTRANCE_DROP * ppp,
        );
        self.vel = Vec2::ZERO;
        self.right = false;
        self.placed = true;
        self.set(Mode::Fall, now, 0.0);
    }

    fn next(&mut self, now: f64, min_x: f32, max_x: f32) {
        let r = self.rand();
        let len = self.rand();
        if r < 0.5 {
            let near_left = self.pos.x < min_x + (max_x - min_x) * 0.15;
            let near_right = self.pos.x > max_x - (max_x - min_x) * 0.15;
            self.right = if near_left {
                true
            } else if near_right {
                false
            } else {
                self.rand() < 0.5
            };
            self.set(Mode::Walk, now, 3.0 + 5.0 * len);
        } else if r < 0.8 {
            self.set(Mode::Rest, now, 1.5 + 3.0 * len);
        } else if r < 0.9 || !self.naps {
            self.set(Mode::Party, now, 3.0);
        } else {
            self.set(Mode::Nap, now, 10.0 + 10.0 * len);
        }
    }

    fn frame(&mut self, ui: &mut Ui) {
        let ctx = ui.ctx().clone();
        pace::begin(&ctx);
        let ppp = ctx.pixels_per_point();
        let now = ctx.input(|i| i.time);
        let dt = self.last.map_or(0.0, |l| (now - l) as f32).clamp(0.0, 0.05);
        self.last = Some(now);

        let size = window_size() * ppp;
        let area = Self::area(&ctx, ppp);
        let ground = area.bottom() - size.y;
        let (min_x, max_x) = (area.left(), (area.right() - size.x).max(area.left()));

        self.overlay.keep(TITLE);
        let cursor = os::cursor();
        self.hover = cursor.is_some_and(|c| self.body(ppp).contains(c));
        let os_down = os::primary_down();
        let os_pressed = os_down && !self.was_down;
        self.was_down = os_down;
        let (ui_down, ui_pressed) =
            ctx.input(|i| (i.pointer.primary_down(), i.pointer.primary_pressed()));
        let down = self
            .press
            .is_some_and(|p| os_down || (ui_down && !p.os_seen));
        if self.input(cursor, ui_pressed || os_pressed, down, dt, ppp, now) {
            self.open = true;
            ctx.request_repaint_of(ViewportId::ROOT);
        }
        if let Some(press) = self.press.as_mut() {
            press.os_seen |= os_down;
        }
        self.step(dt, now, ppp, ground, min_x, max_x);

        let target = self.pos.round();
        if self.sent != Some(target) {
            if !self.overlay.move_to(target) {
                ctx.send_viewport_cmd(ViewportCommand::OuterPosition(target / ppp));
            }
            self.sent = Some(target);
        }
        let passthrough = !(self.hover || self.press.is_some());
        if self.passthrough != Some(passthrough) {
            if !self.overlay.click_through(passthrough) {
                ctx.send_viewport_cmd(ViewportCommand::MousePassthrough(passthrough));
            }
            self.passthrough = Some(passthrough);
        }
        if self.press.is_some_and(|p| p.dragging) {
            ctx.set_cursor_icon(CursorIcon::Grabbing);
        } else if self.hover {
            ctx.set_cursor_icon(CursorIcon::PointingHand);
        }

        let (state, t) = self.pose(now);
        let t = if self.still { state.still_time() } else { t };
        let rect = box_in_window().translate(ui.max_rect().min.to_vec2());
        mascot::draw(
            ui.painter(),
            rect,
            state,
            Id::unique("rust-code-desktop-ferris"),
            t,
        );
        self.schedule(&ctx);
    }

    fn schedule(&self, ctx: &Context) {
        let moving = self.press.is_some() || matches!(self.mode, Mode::Held | Mode::Fall);
        if moving {
            ctx.request_repaint();
        } else if self.still {
            ctx.request_repaint_after(std::time::Duration::from_millis(80));
        } else if matches!(self.mode, Mode::Walk | Mode::Party) && !self.hover {
            ctx.request_repaint();
        } else {
            pace::next_frame(ctx, pace::CALM);
        }
    }

    fn body(&self, ppp: f32) -> Rect {
        Rect::from_min_size(
            self.pos + body_in_window().min.to_vec2() * ppp,
            body_in_window().size() * ppp,
        )
    }

    fn input(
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

    fn step(&mut self, dt: f32, now: f64, ppp: f32, ground: f32, min_x: f32, max_x: f32) {
        match self.mode {
            Mode::Held => return,
            Mode::Fall => {
                self.vel.y += GRAVITY * ppp * dt;
                self.vel.x *= 1.0 - (1.2 * dt).min(1.0);
                self.pos += self.vel * dt;
                if self.pos.x < min_x || self.pos.x > max_x {
                    self.pos.x = self.pos.x.clamp(min_x, max_x);
                    self.vel.x = -self.vel.x * 0.5;
                }
                if self.pos.y >= ground {
                    self.pos.y = ground;
                    self.vel = Vec2::ZERO;
                    self.set(Mode::Party, now, 3.0);
                }
                return;
            }
            Mode::Walk if !self.hover && !self.still => {
                let dir = if self.right { 1.0 } else { -1.0 };
                self.pos.x += dir * WALK_SPEED * ppp * dt;
                if self.pos.x <= min_x {
                    self.right = true;
                } else if self.pos.x >= max_x {
                    self.right = false;
                }
            }
            _ => {}
        }
        self.pos.x = self.pos.x.clamp(min_x, max_x);
        self.pos.y = ground;
        if now >= self.until && !self.hover {
            self.next(now, min_x, max_x);
        }
    }

    fn pose(&self, now: f64) -> (MascotState, f32) {
        let t = now as f32;
        let state = match self.mode {
            Mode::Held | Mode::Fall => MascotState::Held,
            Mode::Party => return (MascotState::Done, (now - self.since) as f32),
            _ if self.hover => MascotState::Waiting,
            Mode::Walk if !self.still => MascotState::Walking { right: self.right },
            Mode::Nap => MascotState::Sleeping,
            Mode::Walk | Mode::Rest => MascotState::Idle,
        };
        (state, t)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn resting_pet() -> Pet {
        let mut pet = *lock(&DesktopFerris::default().pet);
        pet.pos = pos2(500.0, 900.0);
        pet.mode = Mode::Rest;
        pet.until = 1e9;
        pet
    }

    fn at(pet: &mut Pet, cursor: Pos2, down: bool, now: f64) -> bool {
        pet.hover = pet.body(1.0).contains(cursor);
        let pressed = down && !pet.was_down;
        pet.was_down = down;
        pet.input(Some(cursor), pressed, down, 1.0 / 60.0, 1.0, now)
    }

    fn land(pet: &mut Pet, now: &mut f64, ground: f32) {
        for _ in 0..600 {
            *now += 1.0 / 60.0;
            pet.step(1.0 / 60.0, *now, 1.0, ground, 0.0, 1800.0);
            if pet.mode != Mode::Fall {
                break;
            }
        }
    }

    #[test]
    fn he_can_be_carried_again_and_again() {
        let mut pet = resting_pet();
        let ground = pet.pos.y;
        let mut now = 0.0;
        for round in 0..3 {
            let c = pet.body(1.0).center();
            at(&mut pet, c, true, now);
            for i in 1..=6 {
                now += 1.0 / 60.0;
                at(&mut pet, c + vec2(40.0, -25.0) * i as f32, true, now);
            }
            assert_eq!(pet.mode, Mode::Held, "round {round}");
            at(&mut pet, c + vec2(240.0, -150.0), false, now);
            assert_eq!(pet.mode, Mode::Fall, "round {round}");
            land(&mut pet, &mut now, ground);
            assert_eq!(pet.pos.y, ground, "round {round}");
        }
    }

    #[test]
    fn a_click_opens_the_app() {
        let mut pet = resting_pet();
        let c = pet.body(1.0).center();
        assert!(!at(&mut pet, c, true, 0.0));
        assert!(at(&mut pet, c, false, 0.1));
        assert_eq!(pet.mode, Mode::Rest);
    }

    #[test]
    fn a_press_beside_him_does_nothing() {
        let mut pet = resting_pet();
        let c = pet.body(1.0).right_top() + vec2(30.0, -30.0);
        assert!(!at(&mut pet, c, true, 0.0));
        assert!(pet.press.is_none());
        assert!(!at(&mut pet, c, false, 0.1));
    }

    #[test]
    fn he_can_be_carried_and_falls_back_down() {
        let mut pet = resting_pet();
        let start = pet.pos;
        let c = pet.body(1.0).center();
        at(&mut pet, c, true, 0.0);
        for i in 1..=10 {
            at(
                &mut pet,
                c + vec2(-10.0, -30.0) * i as f32,
                true,
                f64::from(i) / 60.0,
            );
        }
        assert_eq!(pet.mode, Mode::Held);
        assert_eq!(pet.pos, start + vec2(-100.0, -300.0));
        assert!(!at(&mut pet, c + vec2(-100.0, -300.0), false, 0.2));
        assert_eq!(pet.mode, Mode::Fall);
        let mut now = 0.2;
        for _ in 0..600 {
            now += 1.0 / 60.0;
            pet.step(1.0 / 60.0, now, 1.0, start.y, 0.0, 1800.0);
            if pet.mode != Mode::Fall {
                break;
            }
        }
        assert_eq!(pet.mode, Mode::Party);
        assert_eq!(pet.pos.y, start.y);
        assert!(pet.pos.x < start.x);
    }

    #[test]
    fn ferris_fits_his_window() {
        let window = Rect::from_min_size(Pos2::ZERO, window_size());
        assert!(window.contains_rect(box_in_window()));
        assert!(window.expand(1.0).contains_rect(body_in_window()));
    }

    #[test]
    fn choices_stay_in_range() {
        let mut pet = *lock(&DesktopFerris::default().pet);
        for i in 0..500 {
            let r = pet.rand();
            assert!((0.0..1.0).contains(&r));
            pet.next(f64::from(i), 0.0, 1000.0);
            assert!(pet.until > pet.since);
            assert_ne!(pet.mode, Mode::Held);
        }
    }
}
