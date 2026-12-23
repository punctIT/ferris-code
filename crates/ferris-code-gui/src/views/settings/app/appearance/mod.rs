mod theme_cards;

use eframe::egui::{Frame, Margin, RichText, Sense, Stroke, Ui, vec2};

use crate::mascot::{Mascot, MascotState};
use crate::state::Action;
use crate::ui::theme::{self, color};
use crate::ui::widgets::{self};
use crate::views::ViewContext;
use crate::views::settings::controls::{section, setting};

const ZOOMS: [f32; 4] = [0.9, 1.0, 1.1, 1.25];

pub(in crate::views::settings) fn show(ui: &mut Ui, cx: &mut ViewContext<'_>) {
    section(ui, "theme");
    theme_cards::show(ui, cx);
    section(ui, "interface");
    setting(
        ui,
        "Interface size",
        "Scales all text and controls.",
        300.0,
        |ui| {
            let zoom = ui.ctx().zoom_factor();
            let selected = ZOOMS
                .iter()
                .position(|z| (z - zoom).abs() < 0.01)
                .unwrap_or(1);
            if let Some(i) = widgets::choice(ui, "zoom", &["90%", "100%", "110%", "125%"], selected)
            {
                cx.act(Action::SetZoom(ZOOMS[i]));
            }
        },
    );
    setting(
        ui,
        "Reduce motion",
        "Panels open instantly, spinners and Ferris stand still.",
        60.0,
        |ui| {
            let on = cx.state.reduce_motion;
            if widgets::toggle(ui, on, "Reduce motion").clicked() {
                cx.state.reduce_motion = !on;
            }
        },
    );
    section(ui, "ferris");
    ferris_card(ui, cx);
    setting(
        ui,
        "Show Ferris",
        "Next to the title on an empty session and while the agent works.",
        60.0,
        |ui| {
            let on = cx.state.prefs.show_mascot;
            if widgets::toggle(ui, on, "Show Ferris").clicked() {
                cx.state.prefs.show_mascot = !on;
            }
        },
    );
    let walks = cx.state.tray && cx.state.prefs.close_to_tray;
    setting(
        ui,
        "Ferris on the desktop",
        if walks {
            "While ferris-code is in the tray, Ferris walks along the bottom of your screen. Drag him to move him, double-click him to open ferris-code."
        } else {
            "Needs “Keep running in the tray” from General."
        },
        60.0,
        |ui| {
            ui.add_enabled_ui(walks, |ui| {
                let on = cx.state.prefs.desktop_ferris;
                if widgets::toggle(ui, on && walks, "Ferris on the desktop").clicked() {
                    cx.state.prefs.desktop_ferris = !on;
                }
            });
        },
    );
    let show = cx.state.prefs.show_mascot;
    setting(
        ui,
        "Let Ferris nap",
        "Ferris falls asleep after a minute without input, and now and then on the desktop.",
        60.0,
        |ui| {
            ui.add_enabled_ui(show, |ui| {
                let on = cx.state.prefs.mascot_naps;
                if widgets::toggle(ui, on, "Let Ferris nap").clicked() {
                    cx.state.prefs.mascot_naps = !on;
                }
            });
        },
    );
}

fn ferris_card(ui: &mut Ui, cx: &ViewContext<'_>) {
    const STATES: [(MascotState, &str); 5] = [
        (MascotState::Idle, "Waiting for you"),
        (MascotState::Thinking, "Thinking"),
        (MascotState::Working, "Working"),
        (MascotState::Done, "Done"),
        (MascotState::Offline, "No connection"),
    ];
    ui.add_space(10.0);
    Frame::new()
        .fill(color::sidebar())
        .stroke(Stroke::new(1.0, color::border()))
        .corner_radius(12)
        .inner_margin(Margin::symmetric(18, 24))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 18.0;
                let i = if cx.state.reduce_motion {
                    0
                } else {
                    (cx.time / 6.0) as usize % STATES.len()
                };
                let (state, label) = STATES[i];
                if cx.state.prefs.show_mascot {
                    ui.add(Mascot::new(state).size(110.0));
                } else {
                    ui.allocate_exact_size(vec2(110.0, 55.0), Sense::hover());
                }
                ui.vertical(|ui| {
                    ui.add_space(4.0);
                    ui.label(
                        RichText::new(label)
                            .font(theme::medium(14.5))
                            .color(color::text()),
                    );
                    ui.label(
                        RichText::new("Ferris shows what the agent is doing.")
                            .font(theme::sans(12.5))
                            .color(color::muted()),
                    );
                });
            });
        });
    ui.ctx()
        .request_repaint_after(std::time::Duration::from_millis(500));
}
