mod accent;
mod background;
mod mascot;
mod text;
mod themes;

use std::path::Path;

use eframe::egui::Ui;

use crate::state::{Action, ThemeChoice};
use crate::ui::widgets;
use crate::views::ViewContext;
use crate::views::settings::controls::{section, setting};

const ZOOMS: [f32; 4] = [0.9, 1.0, 1.1, 1.25];

pub(in crate::views::settings) fn show(ui: &mut Ui, cx: &mut ViewContext<'_>) {
    themes::show(ui, cx);
    light_or_dark(ui, cx);
    accent::show(ui, cx);
    background::show(ui, cx);
    section(ui, "text");
    text::show(ui, cx);
    section(ui, "interface");
    interface(ui, cx);
    section(ui, "mascot");
    mascot::show(ui, cx);
}

fn name_of(file: &Path) -> String {
    let name = file.file_name().unwrap_or(file.as_os_str());
    name.to_string_lossy().into_owned()
}

fn light_or_dark(ui: &mut Ui, cx: &mut ViewContext<'_>) {
    let explained = match cx.state.appearance.look.only() {
        None => "System follows your computer.",
        Some(true) => "This theme is always light.",
        Some(false) => "This theme is always dark.",
    };
    let can_choose = cx.state.appearance.look.only().is_none();
    setting(ui, "Light or dark", explained, 230.0, |ui| {
        ui.add_enabled_ui(can_choose, |ui| {
            let labels = ThemeChoice::ALL.map(ThemeChoice::label);
            let chosen = cx.state.prefs.theme;
            let chosen = ThemeChoice::ALL.iter().position(|choice| *choice == chosen);
            if let Some(i) = widgets::choice(ui, "light-or-dark", &labels, chosen.unwrap_or(0)) {
                cx.state.prefs.theme = ThemeChoice::ALL[i];
            }
        });
    });
}

fn interface(ui: &mut Ui, cx: &mut ViewContext<'_>) {
    setting(
        ui,
        "Interface size",
        "Scales everything: text, buttons and panels.",
        300.0,
        |ui| {
            let zoom = ui.ctx().zoom_factor();
            let mut zooms = ZOOMS.iter();
            let selected = zooms.position(|z| (z - zoom).abs() < 0.01).unwrap_or(1);
            let labels = ["90%", "100%", "110%", "125%"];
            if let Some(i) = widgets::choice(ui, "zoom", &labels, selected) {
                cx.act(Action::SetZoom(ZOOMS[i]));
            }
        },
    );
    setting(
        ui,
        "Reduce motion",
        "Panels open instantly, the background and the mascot stand still.",
        60.0,
        |ui| {
            let on = cx.state.reduce_motion;
            if widgets::toggle(ui, on, "Reduce motion").clicked() {
                cx.state.reduce_motion = !on;
            }
        },
    );
}
