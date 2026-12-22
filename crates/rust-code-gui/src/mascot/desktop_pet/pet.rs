use eframe::egui::{
    Context, CursorIcon, Id, Pos2, Rangef, Rect, Ui, Vec2, ViewportCommand, ViewportId, pos2, vec2,
};

use crate::mascot::desktop_pet::{TITLE, bubble};
use crate::mascot::{self, Cue, MascotState};
use crate::platform;
use crate::state::SharedNotices;
use crate::state::notices::{Notice, Place};
use crate::ui::frame_pacing;

const BOX: Vec2 = vec2(112.0, 56.0);
const WALK_SPEED: f32 = 50.0;
const GRAVITY: f32 = 2600.0;
const DRAG_START: f32 = 6.0;
const ENTRANCE_DROP: f32 = 220.0;
const BESIDE: f32 = 90.0;
const ABOVE: f32 = 66.0;
const BUBBLE_TIP: f32 = 52.0;
const SCREEN_GAP: f32 = 8.0;
const DOUBLE_CLICK: f64 = 0.5;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Mode {
    Walk,
    Rest,
    Tinker,
    Nap,
    Party,
    Held,
    Fall,
    Tell,
}

#[derive(Clone, Copy, Debug)]
struct Press {
    at: Pos2,
    grab: Vec2,
    dragging: bool,
    os_seen: bool,
}

pub(super) struct Pet {
    pub(super) pos: Pos2,
    vel: Vec2,
    mode: Mode,
    since: f64,
    until: f64,
    right: bool,
    seed: u32,
    last: Option<f64>,
    press: Option<Press>,
    poked: Option<f64>,
    was_down: bool,
    cursor: Option<Pos2>,
    hover: bool,
    passthrough: Option<bool>,
    sent: Option<Pos2>,
    pub(super) placed: bool,
    pub(super) open: bool,
    pub(super) naps: bool,
    pub(super) still: bool,
    overlay: platform::Overlay,
    notices: SharedNotices,
    told: Option<u32>,
    bubble: Option<Rect>,
}

fn stage_of_box() -> Rect {
    mascot::stage_rect(Rect::from_min_size(Pos2::ZERO, BOX))
}

fn stage_size() -> Vec2 {
    stage_of_box().size()
}

pub(super) fn window_size() -> Vec2 {
    stage_size() + vec2(2.0 * BESIDE, ABOVE)
}

pub(super) fn stage_in_window() -> Vec2 {
    vec2(BESIDE, ABOVE)
}

fn box_on_stage() -> Rect {
    Rect::from_min_size(Pos2::ZERO - stage_of_box().min.to_vec2(), BOX)
}

fn body_on_stage() -> Rect {
    let b = box_on_stage();
    Rect::from_min_max(
        pos2(b.left() + 0.06 * b.width(), b.top() - 0.12 * b.height()),
        pos2(b.right() - 0.06 * b.width(), b.bottom() + 0.05 * b.height()),
    )
}

impl Pet {
    pub(super) fn new(notices: SharedNotices) -> Self {
        Self {
            pos: Pos2::ZERO,
            vel: Vec2::ZERO,
            mode: Mode::Rest,
            since: 0.0,
            until: 0.0,
            right: false,
            seed: 0x9E37_79B9,
            last: None,
            press: None,
            poked: None,
            was_down: false,
            cursor: None,
            hover: false,
            passthrough: None,
            sent: None,
            placed: false,
            open: false,
            naps: true,
            still: false,
            overlay: platform::Overlay::default(),
            notices,
            told: None,
            bubble: None,
        }
    }

    pub(super) fn leave(&mut self) {
        self.press = None;
        self.passthrough = None;
        self.sent = None;
        self.last = None;
        self.bubble = None;
        self.overlay = platform::Overlay::default();
        if self.mode == Mode::Held {
            self.mode = Mode::Fall;
        }
    }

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
        platform::work_area(monitor)
    }

    pub(super) fn enter(&mut self, ctx: &Context, ppp: f32) {
        let area = Self::area(ctx, ppp);
        let size = stage_size() * ppp;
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
        if r < 0.42 {
            let near_left = self.pos.x < min_x + (max_x - min_x) * 0.15;
            let near_right = self.pos.x > max_x - (max_x - min_x) * 0.15;
            self.right = if near_left {
                true
            } else if near_right {
                false
            } else {
                self.rand() < 0.5
            };
            self.set(Mode::Walk, now, 6.0 + 5.0 * len);
        } else if r < 0.68 {
            self.set(Mode::Rest, now, 11.0 + 5.0 * len);
        } else if r < 0.84 {
            self.set(Mode::Tinker, now, 11.0 + 5.0 * len);
        } else if r < 0.92 || !self.naps {
            self.set(Mode::Party, now, mascot::CELEBRATION);
        } else {
            self.set(Mode::Nap, now, 14.0 + 8.0 * len);
        }
    }

    fn listen(&mut self, now: f64) -> Option<(Notice, usize)> {
        let mut notices = self.notices.lock();
        if notices.place() != Place::Pet {
            return None;
        }
        notices.pass(now, self.hover || self.press.is_some(), self.still);
        let notice = notices.list().first()?.clone();
        Some((notice, notices.list().len() - 1))
    }

    fn react(&mut self, news: Option<u32>, now: f64, min_x: f32, max_x: f32) {
        let free = !matches!(self.mode, Mode::Held | Mode::Fall);
        let telling = self.mode == Mode::Tell;
        match news {
            Some(number) if free && !(telling && self.told == Some(number)) => {
                self.told = Some(number);
                self.set(Mode::Tell, now, f32::INFINITY);
            }
            None if telling => self.next(now, min_x, max_x),
            _ => {}
        }
    }

    fn clicked(&mut self, news: Option<&Notice>, on_bubble: bool, now: f64) {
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

    fn on_bubble(&self, cursor: Pos2, ppp: f32) -> bool {
        let at = Pos2::ZERO + (cursor - self.pos) / ppp + stage_in_window();
        self.bubble.is_some_and(|bubble| bubble.contains(at))
    }

    fn touches(&self, cursor: Pos2, ppp: f32) -> bool {
        self.body(ppp).contains(cursor) || self.on_bubble(cursor, ppp)
    }

    fn feel(&mut self, cursor: Option<Pos2>, ppp: f32) {
        let moved = cursor != self.cursor;
        self.cursor = cursor;
        let over = cursor.is_some_and(|c| self.touches(c, ppp));
        self.hover = over && (self.hover || moved);
    }

    fn catches(&self, cursor: Option<Pos2>) -> bool {
        self.passthrough == Some(false) && cursor.is_some_and(|c| self.overlay.is_on_top_at(c))
    }

    pub(super) fn frame(&mut self, ui: &mut Ui) {
        let ctx = ui.ctx().clone();
        frame_pacing::begin(&ctx);
        let ppp = ctx.pixels_per_point();
        let now = ctx.input(|i| i.time);
        let dt = self.last.map_or(0.0, |l| (now - l) as f32).clamp(0.0, 0.05);
        self.last = Some(now);

        let size = stage_size() * ppp;
        let area = Self::area(&ctx, ppp);
        let ground = area.bottom() - size.y;
        let (min_x, max_x) = (area.left(), (area.right() - size.x).max(area.left()));

        self.overlay.keep(TITLE);
        let cursor = platform::cursor();
        self.feel(cursor, ppp);
        let news = self.listen(now);
        self.react(news.as_ref().map(|(n, _)| n.number), now, min_x, max_x);
        let os_down = platform::primary_down();
        let os_pressed = os_down && !self.was_down && self.catches(cursor);
        self.was_down = os_down;
        let (ui_down, ui_pressed) =
            ctx.input(|i| (i.pointer.primary_down(), i.pointer.primary_pressed()));
        let down = self
            .press
            .is_some_and(|p| os_down || (ui_down && !p.os_seen));
        let on_bubble = cursor.is_some_and(|c| self.on_bubble(c, ppp));
        if self.input(cursor, ui_pressed || os_pressed, down, dt, ppp, now) {
            self.clicked(news.as_ref().map(|(notice, _)| notice), on_bubble, now);
            ctx.request_repaint_of(ViewportId::ROOT);
        }
        if let Some(press) = self.press.as_mut() {
            press.os_seen |= os_down;
        }
        self.step(dt, now, ppp, ground, min_x, max_x);

        let target = (self.pos - stage_in_window() * ppp).round();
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
        if self.press.is_some() || self.hover {
            let dragging = self.press.is_some_and(|p| p.dragging);
            ctx.set_cursor_icon(if on_bubble && !dragging {
                CursorIcon::PointingHand
            } else {
                CursorIcon::Move
            });
        }

        let window = ui.max_rect().min.to_vec2();
        let rect = box_on_stage().translate(window + stage_in_window());
        mascot::draw(
            ui.painter(),
            rect,
            self.cue(),
            Id::unique("rust-code-desktop-ferris"),
            self.still,
        );
        self.bubble = news.map(|(notice, waiting)| {
            let tip = rect.center_top() - vec2(0.0, BUBBLE_TIP);
            let on_screen = |x: f32| (x - target.x) / ppp + window.x;
            let across = Rangef::new(
                on_screen(area.left()).max(window.x) + SCREEN_GAP,
                on_screen(area.right()).min(ui.max_rect().right()) - SCREEN_GAP,
            );
            let hover = self.hover;
            bubble::show(ui.painter(), tip, across, &notice, waiting, hover).translate(-window)
        });
        self.schedule(&ctx);
    }

    fn schedule(&self, ctx: &Context) {
        let moving = self.press.is_some() || matches!(self.mode, Mode::Held | Mode::Fall);
        if moving {
            ctx.request_repaint();
        } else if self.still {
            ctx.request_repaint_after(std::time::Duration::from_millis(80));
        } else if matches!(self.mode, Mode::Tell | Mode::Party) {
            frame_pacing::next_frame(ctx, frame_pacing::LIVELY);
        } else {
            frame_pacing::next_frame(ctx, frame_pacing::CALM);
        }
    }

    fn body(&self, ppp: f32) -> Rect {
        Rect::from_min_size(
            self.pos + body_on_stage().min.to_vec2() * ppp,
            body_on_stage().size() * ppp,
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
                    self.set(Mode::Party, now, mascot::CELEBRATION);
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

    fn cue(&self) -> Cue {
        let state = match self.mode {
            Mode::Held | Mode::Fall => return MascotState::Held.into(),
            Mode::Party => return Cue::again(MascotState::Done, self.since),
            Mode::Tell => return Cue::again(MascotState::Announcing, self.since),
            _ if self.hover => return MascotState::Waiting.into(),
            Mode::Walk if !self.still => MascotState::Walking { right: self.right },
            Mode::Nap => MascotState::Sleeping,
            Mode::Tinker => MascotState::Working,
            Mode::Walk | Mode::Rest => MascotState::Idle,
        };
        Cue::one_act(state, self.since)
    }
}

#[cfg(test)]
mod tests {
    use common::SessionId;

    use super::*;
    use crate::state::notices::News;

    fn resting_pet() -> Pet {
        let mut pet = Pet::new(SharedNotices::default());
        pet.pos = pos2(500.0, 900.0);
        pet.mode = Mode::Rest;
        pet.until = 1e9;
        pet
    }

    fn at(pet: &mut Pet, cursor: Pos2, down: bool, now: f64) -> bool {
        pet.feel(Some(cursor), 1.0);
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
    fn only_a_double_click_opens_the_app() {
        let mut pet = resting_pet();
        let c = pet.body(1.0).center();
        let click = |pet: &mut Pet, now: f64| {
            assert!(!at(pet, c, true, now));
            assert!(at(pet, c, false, now + 0.05));
            pet.clicked(None, false, now + 0.05);
            std::mem::take(&mut pet.open)
        };
        assert!(!click(&mut pet, 0.0));
        assert_eq!(pet.mode, Mode::Party);
        assert!(!click(&mut pet, 1.0));
        assert!(click(&mut pet, 1.3));
        assert!(!click(&mut pet, 1.5));
    }

    #[test]
    fn walking_under_a_still_cursor_catches_nothing() {
        let mut pet = resting_pet();
        let c = pet.body(1.0).center();
        let away = vec2(400.0, 0.0);
        pet.pos += away;
        at(&mut pet, c, false, 0.0);
        pet.pos -= away;
        assert!(!at(&mut pet, c, true, 0.1));
        assert!(!at(&mut pet, c, false, 0.2));
        assert!(!at(&mut pet, c + vec2(1.0, 0.0), false, 0.3));
        assert!(!at(&mut pet, c + vec2(1.0, 0.0), true, 0.4));
        assert!(at(&mut pet, c + vec2(1.0, 0.0), false, 0.5));
    }

    #[test]
    fn a_click_that_goes_to_another_window_is_not_his() {
        let mut pet = resting_pet();
        let c = Some(pet.body(1.0).center());
        assert!(!pet.catches(c));
        pet.passthrough = Some(true);
        assert!(!pet.catches(c));
        pet.passthrough = Some(false);
        assert!(!pet.catches(c));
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
        let stage = stage_in_window();
        assert!(window.contains_rect(box_on_stage().translate(stage)));
        assert!(window.contains_rect(body_on_stage().translate(stage)));
        let widest_shift = bubble::WIDTH / 2.0 + SCREEN_GAP - stage_size().x / 2.0;
        assert!(window.width() / 2.0 >= widest_shift + bubble::WIDTH / 2.0);
    }

    #[test]
    fn he_tells_the_news_and_a_click_opens_that_session() {
        let mut pet = resting_pet();
        pet.notices.lock().go(Place::Pet);
        assert!(pet.listen(0.0).is_none());
        for id in 1..=2 {
            pet.notices
                .lock()
                .raise(SessionId(id), News::AnswerReady, "Session");
        }
        let mut now = 0.0;
        let mut hear = |pet: &mut Pet, secs: f64| {
            let mut told = None;
            for _ in 0..(secs * 60.0) as usize {
                now += 1.0 / 60.0;
                let news = pet.listen(now);
                pet.react(news.as_ref().map(|(n, _)| n.number), now, 0.0, 1800.0);
                told = news.map(|(notice, waiting)| (notice.session.0, waiting));
            }
            told
        };
        assert_eq!(hear(&mut pet, 1.0), Some((1, 1)));
        assert_eq!(pet.mode, Mode::Tell);
        assert_eq!(pet.cue().state, MascotState::Announcing);
        let first = pet.cue();
        assert_eq!(hear(&mut pet, 6.5), Some((2, 0)));
        assert_ne!(pet.cue(), first);

        let c = pet.body(1.0).center();
        assert!(!at(&mut pet, c, true, 8.0));
        assert!(at(&mut pet, c, false, 8.1));
        let (notice, _) = pet.listen(8.1).unwrap();
        pet.clicked(Some(&notice), false, 8.1);
        assert_eq!(pet.notices.lock().take_opened(), None);
        assert_eq!(pet.mode, Mode::Tell);
        pet.clicked(Some(&notice), true, 9.0);
        assert_eq!(pet.notices.lock().take_opened(), Some(SessionId(2)));
        assert!(!pet.open);
        assert_eq!(hear(&mut pet, 1.0), None);
        assert_ne!(pet.mode, Mode::Tell);
    }

    #[test]
    fn the_bubble_is_part_of_him() {
        let mut pet = resting_pet();
        let above = pet.pos + vec2(stage_size().x / 2.0, -30.0);
        assert!(!pet.touches(above, 1.0) && !pet.on_bubble(above, 1.0));
        let middle = window_size().x / 2.0;
        pet.bubble = Some(Rect::from_center_size(
            pos2(middle, ABOVE - 30.0),
            vec2(100.0, 40.0),
        ));
        assert!(pet.touches(above, 1.0) && pet.on_bubble(above, 1.0));
        assert!(!pet.on_bubble(pet.body(1.0).center(), 1.0));
        assert!(!pet.touches(above - vec2(60.0, 0.0), 1.0));
    }

    #[test]
    fn he_gets_around_to_everything() {
        let mut pet = Pet::new(SharedNotices::default());
        let mut seen = Vec::new();
        for i in 0..500 {
            pet.next(f64::from(i), 0.0, 1000.0);
            if !seen.contains(&pet.mode) {
                seen.push(pet.mode);
            }
        }
        for mode in [Mode::Walk, Mode::Rest, Mode::Tinker, Mode::Party, Mode::Nap] {
            assert!(seen.contains(&mode), "{mode:?}");
        }
        pet.naps = false;
        for i in 0..500 {
            pet.next(f64::from(i), 0.0, 1000.0);
            assert_ne!(pet.mode, Mode::Nap);
        }
    }

    #[test]
    fn every_mode_plays_its_own_state() {
        let mut pet = resting_pet();
        let mut state = |mode, hover| {
            pet.mode = mode;
            pet.hover = hover;
            pet.cue().state
        };
        assert_eq!(state(Mode::Rest, false), MascotState::Idle);
        assert_eq!(state(Mode::Tinker, false), MascotState::Working);
        assert_eq!(state(Mode::Tinker, true), MascotState::Waiting);
        assert_eq!(state(Mode::Fall, true), MascotState::Held);
        assert_eq!(
            state(Mode::Walk, false),
            MascotState::Walking { right: false }
        );
    }

    #[test]
    fn choices_stay_in_range() {
        let mut pet = Pet::new(SharedNotices::default());
        for i in 0..500 {
            let r = pet.rand();
            assert!((0.0..1.0).contains(&r));
            pet.next(f64::from(i), 0.0, 1000.0);
            assert!(pet.until > pet.since);
            assert_ne!(pet.mode, Mode::Held);
        }
    }
}
