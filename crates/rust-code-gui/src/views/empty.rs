use eframe::egui::{
    CursorIcon, Frame, Id, LayerId, Margin, Order, Pos2, Rect, Sense, Ui, Vec2, vec2,
};

use common::SessionKind;

use super::{Ctx, composer};
use crate::mascot::{self, MascotState};
use crate::theme::{self, color};

const COLUMN: f32 = 720.0;
const MASCOT: f32 = 150.0;

pub fn show(ui: &mut Ui, cx: &mut Ctx<'_>) {
    let content = 75.0 + 20.0 + 150.0;
    let top = ((ui.available_height() - content) / 2.0 - 70.0).max(48.0);
    ui.add_space(top);

    Frame::new()
        .inner_margin(Margin::symmetric(24, 0))
        .show(ui, |ui| {
            super::centered(ui, COLUMN, |ui| {
                ui.spacing_mut().item_spacing.y = 20.0;
                let ferris = cx.state.prefs.show_mascot.then(|| ferris_state(cx));
                title_row(ui, ferris);
                let kind = cx.state.kind;
                let workspace = cx.state.composer.workspace.clone();
                composer::show(
                    ui,
                    cx,
                    composer::Options {
                        kind,
                        rows: 3,
                        menu_down: true,
                        busy: false,
                        workspace: (kind == SessionKind::Code).then_some(&workspace),
                    },
                );
            });
        });
}

fn ferris_state(cx: &Ctx<'_>) -> MascotState {
    const SLEEP_AFTER: f64 = 60.0;
    if cx.state.prefs.mascot_naps && cx.time - cx.state.last_input > SLEEP_AFTER {
        MascotState::Sleeping
    } else {
        MascotState::Idle
    }
}

fn title_row(ui: &mut Ui, state: Option<MascotState>) {
    let galley = ui.painter().layout_no_wrap(
        "What are we building?".into(),
        theme::medium(32.0),
        color::TEXT,
    );
    let gap = 20.0;
    let mascot_w = if state.is_some() { gap + MASCOT } else { 0.0 };
    let total = galley.size().x + mascot_w;
    let (row, resp) = ui.allocate_exact_size(
        Vec2::new(ui.available_width(), MASCOT / 2.0),
        Sense::hover(),
    );
    let left = row.center().x - total / 2.0;
    let title_width = galley.size().x;
    ui.painter().galley(
        Pos2::new(left, row.center().y - galley.size().y / 2.0),
        galley,
        color::TEXT,
    );
    if let Some(state) = state {
        let mascot_box = Rect::from_min_size(
            Pos2::new(left + title_width + gap, row.top()),
            Vec2::new(MASCOT, MASCOT / 2.0),
        );
        toy(ui, mascot_box, state, resp.id.with("ferris"));
    }
}

#[derive(Clone, Copy, Default)]
struct Toy {
    offset: Vec2,
    vel: Vec2,
    held: bool,
    poked: Option<f64>,
    last: Option<f64>,
}

const SPRING: f32 = 110.0;
const DAMPING: f32 = 9.0;
const POKE: f64 = 3.0;
const FLING: f32 = 0.35;
const MAX_FLING: f32 = 700.0;

fn toy(ui: &mut Ui, home: Rect, resting: MascotState, id: Id) {
    let ctx = ui.ctx().clone();
    let now = ctx.input(|i| i.time);
    let reduce = mascot::reduce_motion(&ctx);
    let mut toy: Toy = ctx.data(|d| d.get_temp(id)).unwrap_or_default();
    let dt = toy.last.map_or(0.0, |l| (now - l) as f32).clamp(0.0, 0.05);
    toy.last = Some(now);

    let rect = home.translate(toy.offset);
    let hit = Rect::from_min_max(
        rect.min + vec2(0.08 * rect.width(), -0.1 * rect.height()),
        rect.max - vec2(0.08 * rect.width(), 0.0),
    );
    let resp = ui.interact(hit, id.with("grab"), Sense::click_and_drag());
    if resp.dragged() {
        toy.held = true;
        toy.poked = None;
        toy.offset += resp.drag_delta();
        let fling = ctx.input(|i| i.pointer.velocity()) * FLING;
        toy.vel = fling.normalized() * fling.length().min(MAX_FLING);
    } else if toy.held {
        toy.held = false;
        if reduce {
            toy.offset = Vec2::ZERO;
            toy.vel = Vec2::ZERO;
        }
    } else if toy.offset != Vec2::ZERO || toy.vel != Vec2::ZERO {
        let steps = 4;
        let h = dt / steps as f32;
        for _ in 0..steps {
            toy.vel += (-SPRING * toy.offset - DAMPING * toy.vel) * h;
            toy.offset += toy.vel * h;
        }
        if toy.offset.length() < 0.4 && toy.vel.length() < 6.0 {
            toy.offset = Vec2::ZERO;
            toy.vel = Vec2::ZERO;
        }
    }
    if resp.clicked() {
        toy.poked = Some(now);
    }
    if resp.dragged() {
        ctx.set_cursor_icon(CursorIcon::Grabbing);
    } else if resp.hovered() {
        ctx.set_cursor_icon(CursorIcon::Grab);
    }

    let flying = toy.held || toy.offset.length() > 6.0 || toy.vel.length() > 80.0;
    let poke = toy.poked.map(|at| now - at).filter(|age| *age < POKE);
    let (state, t) = match poke {
        _ if flying => (MascotState::Held, now as f32),
        Some(age) => (MascotState::Done, age as f32),
        None if resp.hovered() && resting == MascotState::Idle => {
            (MascotState::Waiting, now as f32)
        }
        None => (resting, now as f32),
    };
    let t = if reduce { state.still_time() } else { t };
    let rect = home.translate(toy.offset);
    if toy.offset == Vec2::ZERO {
        mascot::draw(ui.painter(), rect, state, id, t);
    } else {
        let painter = ctx.layer_painter(LayerId::new(Order::Foreground, id.with("lifted")));
        mascot::draw(&painter, rect, state, id, t);
    }
    if toy.held || toy.offset != Vec2::ZERO || toy.vel != Vec2::ZERO {
        ctx.request_repaint();
    } else if !reduce || poke.is_some() {
        crate::pace::next_frame(&ctx, crate::pace::LIVELY);
    }
    ctx.data_mut(|d| d.insert_temp(id, toy));
}

#[cfg(test)]
mod tests {
    use eframe::egui::{Context, Event, Modifiers, PointerButton, RawInput, pos2};

    use super::*;

    fn home() -> Rect {
        Rect::from_min_size(pos2(300.0, 200.0), vec2(112.0, 56.0))
    }

    fn frame(ctx: &Context, time: f64, events: Vec<Event>) -> Toy {
        let id = Id::unique("toy-test");
        let input = RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(800.0, 600.0))),
            time: Some(time),
            events,
            ..Default::default()
        };
        let mut out = ctx.run_ui(input, |ui| toy(ui, home(), MascotState::Idle, id));
        out.textures_delta.clear();
        ctx.data(|d| d.get_temp(id)).unwrap_or_default()
    }

    fn button(pos: Pos2, pressed: bool) -> Event {
        Event::PointerButton {
            pos,
            button: PointerButton::Primary,
            pressed,
            modifiers: Modifiers::NONE,
        }
    }

    #[test]
    fn ferris_follows_the_mouse_and_springs_home() {
        let ctx = Context::default();
        let grab = home().center();
        let mut t = 0.0;
        frame(&ctx, t, vec![Event::PointerMoved(grab)]);
        t += 0.016;
        frame(&ctx, t, vec![button(grab, true)]);
        let mut to = grab;
        for _ in 0..8 {
            t += 0.016;
            to += vec2(-15.0, 20.0);
            frame(&ctx, t, vec![Event::PointerMoved(to)]);
        }
        let held = frame(&ctx, t + 0.016, vec![]);
        assert!(held.held);
        assert!(
            (held.offset - (to - grab)).length() < 16.0,
            "{:?}",
            held.offset
        );

        t += 0.032;
        frame(&ctx, t, vec![button(to, false)]);
        let mut max_after = 0.0f32;
        for _ in 0..120 {
            t += 0.016;
            let toy = frame(&ctx, t, vec![]);
            max_after = max_after.max(toy.offset.length());
        }
        let back = frame(&ctx, t + 0.016, vec![]);
        assert!(!back.held);
        assert_eq!(back.offset, Vec2::ZERO);
        assert!(max_after <= (to - grab).length() + 70.0, "{max_after}");
    }

    #[test]
    fn a_click_makes_him_celebrate() {
        let ctx = Context::default();
        let at = home().center();
        frame(&ctx, 0.0, vec![Event::PointerMoved(at)]);
        frame(&ctx, 0.016, vec![button(at, true)]);
        let toy = frame(&ctx, 0.05, vec![button(at, false)]);
        assert_eq!(toy.poked, Some(0.05));
        assert_eq!(toy.offset, Vec2::ZERO);
    }
}
