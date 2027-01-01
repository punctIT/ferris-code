mod news;
mod pointer;
#[cfg(test)]
mod tests;
mod walking;

use eframe::egui::{
    Context, CursorIcon, Id, Pos2, Rangef, Rect, Ui, Vec2, ViewportCommand, ViewportId, pos2, vec2,
};

use crate::mascot::desktop_pet::{TITLE, bubble};
use crate::mascot::{self, Cue, MascotState};
use crate::platform::screen::{self, Overlay};
use crate::state::SharedNotices;
use crate::ui::motion::frame_pacing;

const BOX: Vec2 = vec2(112.0, 56.0);
const ENTRANCE_DROP: f32 = 220.0;
const BESIDE: f32 = 90.0;
const ABOVE: f32 = 66.0;
const BUBBLE_TIP: f32 = 52.0;
const SCREEN_GAP: f32 = 8.0;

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
    body: Rect,
    pub(super) open: bool,
    pub(super) naps: bool,
    pub(super) still: bool,
    overlay: Overlay,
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
            body: box_on_stage(),
            open: false,
            naps: true,
            still: false,
            overlay: Overlay::default(),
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
        self.overlay = Overlay::default();
        if self.mode == Mode::Held {
            self.mode = Mode::Fall;
        }
    }

    fn set(&mut self, mode: Mode, now: f64, secs: f32) {
        self.mode = mode;
        self.since = now;
        self.until = now + f64::from(secs);
    }

    fn area(ctx: &Context, ppp: f32) -> Rect {
        let monitor = ctx.input(|i| i.viewport().monitor_size).map(|s| s * ppp);
        screen::work_area(monitor)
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

        self.body = mascot::body(&ctx, box_on_stage());
        self.overlay.keep(TITLE);
        let cursor = screen::cursor();
        self.feel(cursor, ppp);
        let news = self.listen(now);
        self.react(news.as_ref().map(|(n, _)| n.number), now, min_x, max_x);
        let os_down = screen::primary_down();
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
        let parts = [
            Some(self.body(ppp).translate(-target.to_vec2())),
            self.bubble.map(|b| b * ppp),
        ];
        let parts: Vec<Rect> = parts.into_iter().flatten().collect();
        self.overlay.catch_at(&parts);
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
            Id::unique("ferris-code-desktop-ferris"),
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
            self.pos + self.body.min.to_vec2() * ppp,
            self.body.size() * ppp,
        )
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
