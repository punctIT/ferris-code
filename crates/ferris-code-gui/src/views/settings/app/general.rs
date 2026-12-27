use eframe::egui::Ui;

use common::PermissionMode;

use crate::state::Action;
use crate::ui::widgets;
use crate::views::ViewContext;
use crate::views::settings::controls::{section, setting};
use crate::views::settings::providers::models::default_model;

pub(in crate::views::settings) fn show(ui: &mut Ui, cx: &mut ViewContext<'_>) {
    section(ui, "models");
    setting(
        ui,
        "Default model",
        "For new sessions. Each session keeps its own, which you change under its text box.",
        240.0,
        |ui| default_model(ui, cx),
    );
    setting(
        ui,
        "Permission mode",
        "For new sessions. Shift+Tab changes the open one.",
        400.0,
        |ui| {
            let modes = PermissionMode::ALL;
            let selected = modes
                .iter()
                .position(|m| *m == cx.state.prefs.mode)
                .unwrap_or(0);
            if let Some(i) = widgets::choice(
                ui,
                "mode",
                &["Ask", "Auto-accept", "Plan", "Full auto"],
                selected,
            ) {
                cx.act(Action::SetUsualMode(modes[i]));
            }
        },
    );
    if let Some(lock) = cx.store.lock.filter(|lock| lock.possible) {
        let label = "Run commands in a sandbox";
        setting(
            ui,
            label,
            "What the agent runs can only change the project, can't open your other files and has no internet. When a command needs more, you are asked first.",
            60.0,
            |ui| {
                if widgets::toggle(ui, lock.on, label).clicked() {
                    cx.act(Action::LockCommands(!lock.on));
                }
            },
        );
    }
    section(ui, "window");
    let tray = cx.state.tray;
    setting(
        ui,
        "Keep running in the tray",
        if tray {
            "Closing the window hides ferris-code next to the clock. Quit it from the tray menu or with Ctrl+Q."
        } else {
            "There is no system tray here, so closing the window quits ferris-code."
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
