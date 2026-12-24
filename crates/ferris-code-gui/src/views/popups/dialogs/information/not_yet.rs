use eframe::egui::{Pos2, Rect, Ui, Vec2, pos2, vec2};

use crate::mascot::{Mascot, MascotState};
use crate::ui::surfaces::glass;
use crate::ui::widgets::Button;
use crate::views::popups::dialogs::{Choice, meaning, title};

const SCENE: f32 = 196.0;

const CRABS: [(MascotState, Pos2, f32); 5] = [
    (MascotState::Thinking, pos2(0.35, 0.36), 84.0),
    (MascotState::Idle, pos2(0.67, 0.36), 84.0),
    (MascotState::Working, pos2(0.17, 0.76), 112.0),
    (MascotState::Working, pos2(0.5, 0.76), 112.0),
    (MascotState::Working, pos2(0.83, 0.76), 112.0),
];

pub(in crate::views::popups::dialogs) fn show(ui: &mut Ui, what: &str) -> Option<Choice> {
    glass::inset().show(ui, |ui| {
        let size = vec2(ui.available_width(), SCENE);
        let (scene, _) = ui.allocate_exact_size(size, eframe::egui::Sense::hover());
        for (state, place, width) in CRABS {
            let feet = scene.min + place.to_vec2() * scene.size();
            let area = Rect::from_center_size(feet, vec2(width, width / 2.0));
            ui.put(area, Mascot::new(state).size(width));
        }
    });
    ui.add_space(20.0);
    title(ui, "Not implemented yet");
    ui.add_space(8.0);
    meaning(
        ui,
        &format!("“{what}” isn't ready, but the crabs are working on it."),
    );
    ui.add_space(24.0);
    let size = Vec2::new(ui.available_width(), 40.0);
    let closed = Button::quiet("Got it").size(size).show(ui).clicked();
    closed.then_some(Choice::Cancel)
}
