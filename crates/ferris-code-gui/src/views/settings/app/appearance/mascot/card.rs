use std::time::Duration;

use eframe::egui::{Frame, Margin, RichText, Sense, Stroke, Ui, vec2};

use crate::mascot::{Mascot, MascotState};
use crate::ui::theme::{self, color};
use crate::views::ViewContext;

const FERRIS: f32 = 110.0;
const OWN: f32 = 82.0;
const SIDES: Margin = Margin::symmetric(18, 0);
const STATES: [(MascotState, &str); 5] = [
    (MascotState::Idle, "Waiting for you"),
    (MascotState::Thinking, "Thinking"),
    (MascotState::Working, "Working"),
    (MascotState::Done, "Done"),
    (MascotState::Offline, "No connection"),
];

pub(super) fn show(ui: &mut Ui, cx: &ViewContext<'_>, name: &str) {
    ui.add_space(10.0);
    let still = cx.state.reduce_motion;
    let is_own = cx.state.appearance.look.mascot.is_some();
    let (size, margin) = match is_own {
        true => (
            OWN,
            Margin {
                top: 34,
                bottom: 20,
                ..SIDES
            },
        ),
        false => (
            FERRIS,
            Margin {
                top: 24,
                bottom: 24,
                ..SIDES
            },
        ),
    };
    let turn = if still { 0 } else { (cx.time / 6.0) as usize };
    let (state, label) = STATES[turn % STATES.len()];
    Frame::new()
        .fill(color::sidebar())
        .stroke(Stroke::new(1.0, color::border()))
        .corner_radius(12)
        .inner_margin(margin)
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 18.0;
                if cx.state.prefs.show_mascot {
                    ui.add(Mascot::new(state).size(size));
                } else {
                    ui.allocate_exact_size(vec2(size, size / 2.0), Sense::hover());
                }
                ui.vertical(|ui| {
                    ui.add_space(if is_own { 0.0 } else { 4.0 });
                    let label = RichText::new(label).font(theme::medium(14.5));
                    ui.label(label.color(color::text()));
                    let what = format!("{name} shows what the agent is doing.");
                    let what = RichText::new(what).font(theme::sans(12.5));
                    ui.label(what.color(color::muted()));
                });
            });
        });
    ui.ctx().request_repaint_after(Duration::from_millis(500));
}
