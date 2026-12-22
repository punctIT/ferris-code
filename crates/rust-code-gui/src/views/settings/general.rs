use eframe::egui::Ui;

use common::PermissionMode;

use crate::state::Action;
use crate::ui::widgets;
use crate::views::ViewContext;
use crate::views::settings::controls::{section, setting};
use crate::views::settings::models::default_model;

pub(super) fn show(ui: &mut Ui, cx: &mut ViewContext<'_>) {
    section(ui, "models");
    setting(
        ui,
        "Default model",
        "Used for new messages. You can still switch from the composer.",
        240.0,
        |ui| default_model(ui, cx),
    );
    setting(
        ui,
        "Permission mode",
        "How freely the agent edits files in code sessions. Shift+Tab cycles it.",
        320.0,
        |ui| {
            let modes = PermissionMode::ALL;
            let selected = modes
                .iter()
                .position(|m| *m == cx.state.composer.mode)
                .unwrap_or(0);
            if let Some(i) = widgets::choice(ui, "mode", &["Ask", "Auto-accept", "Plan"], selected)
            {
                cx.act(Action::SetMode(modes[i]));
            }
        },
    );
    section(ui, "window");
    let tray = cx.state.tray;
    setting(
        ui,
        "Keep running in the tray",
        if tray {
            "Closing the window hides rust-code next to the clock. Quit it from the tray menu or with Ctrl+Q."
        } else {
            "There is no system tray here, so closing the window quits rust-code."
        },
        60.0,
        |ui| {
            ui.add_enabled_ui(tray, |ui| {
                let on = cx.state.prefs.close_to_tray;
                if widgets::toggle(ui, on && tray, "Keep running in the tray").clicked() {
                    cx.state.prefs.close_to_tray = !on;
                }
            });
        },
    );
    section(ui, "notifications");
    setting(
        ui,
        "Tell me when an answer is ready",
        "A small card in the corner of the screen when you are looking at something else.",
        60.0,
        |ui| {
            let on = cx.state.prefs.announce_answers;
            if widgets::toggle(ui, on, "Tell me when an answer is ready").clicked() {
                cx.state.prefs.announce_answers = !on;
            }
        },
    );
    section(ui, "composer");
    setting(
        ui,
        "Send messages with",
        "The other combination adds a new line.",
        240.0,
        |ui| {
            let prefs = &mut cx.state.prefs;
            let selected = usize::from(!prefs.send_with_enter);
            if let Some(i) = widgets::choice(ui, "send", &["Enter", "Ctrl+Enter"], selected) {
                prefs.send_with_enter = i == 0;
            }
        },
    );
}
