mod card;
mod who;

use eframe::egui::Ui;

use crate::ui::widgets;
use crate::views::ViewContext;
use crate::views::settings::controls::setting;

pub(super) fn show(ui: &mut Ui, cx: &mut ViewContext<'_>) {
    let name = cx.state.appearance.look.mascot_name().to_owned();
    card::show(ui, cx, &name);
    who::show(ui, cx);
    let shown = cx.state.prefs.show_mascot;
    let label = format!("Show {name}");
    let explained = "Next to the title on an empty session and while the agent works.";
    setting(ui, &label, explained, 60.0, |ui| {
        if widgets::toggle(ui, shown, &label).clicked() {
            cx.state.prefs.show_mascot = !shown;
        }
    });
    let walks = cx.state.tray && cx.state.prefs.close_to_tray;
    let label = format!("{name} on the desktop");
    let explained = if walks {
        format!(
            "While ferris-code is in the tray, {name} walks along the bottom of your screen. Drag to move, double-click to open ferris-code."
        )
    } else {
        "Needs “Keep running in the tray” from General.".to_owned()
    };
    setting(ui, &label, &explained, 60.0, |ui| {
        ui.add_enabled_ui(walks, |ui| {
            let on = cx.state.prefs.desktop_ferris;
            if widgets::toggle(ui, on && walks, &label).clicked() {
                cx.state.prefs.desktop_ferris = !on;
            }
        });
    });
    let label = format!("Let {name} nap");
    let explained = format!(
        "{name} falls asleep after a minute without input, and now and then on the desktop."
    );
    setting(ui, &label, &explained, 60.0, |ui| {
        ui.add_enabled_ui(shown, |ui| {
            let on = cx.state.prefs.mascot_naps;
            if widgets::toggle(ui, on, &label).clicked() {
                cx.state.prefs.mascot_naps = !on;
            }
        });
    });
}
