//! Ecranul gol: "What are we building?" cu Ferris lângă titlu, centrați, și composer-ul.

use eframe::egui::{Frame, Margin, Pos2, Rect, Sense, Ui, Vec2};

use common::SessionKind;

use super::{Ctx, composer};
use crate::mascot::{self, MascotState};
use crate::theme::{self, color};

const COLUMN: f32 = 720.0;
const MASCOT: f32 = 150.0;

pub fn show(ui: &mut Ui, cx: &mut Ctx<'_>) {
    // titlul (75) + spațiu (20) + composer (~150), puțin mai sus de mijloc
    let content = 75.0 + 20.0 + 150.0;
    let top = ((ui.available_height() - content) / 2.0 - 70.0).max(48.0);
    ui.add_space(top);

    Frame::new()
        .inner_margin(Margin::symmetric(24, 0))
        .show(ui, |ui| {
            super::centered(ui, COLUMN, |ui| {
                ui.spacing_mut().item_spacing.y = 20.0;
                title_row(ui, ferris_state(cx));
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

/// După un minut fără nicio mișcare, Ferris adoarme.
fn ferris_state(cx: &Ctx<'_>) -> MascotState {
    const SLEEP_AFTER: f64 = 60.0;
    if cx.time - cx.state.last_input > SLEEP_AFTER {
        MascotState::Sleeping
    } else {
        MascotState::Idle
    }
}

/// Titlul și mascota, centrați împreună.
fn title_row(ui: &mut Ui, state: MascotState) {
    let galley = ui.painter().layout_no_wrap(
        "What are we building?".into(),
        theme::medium(32.0),
        color::TEXT,
    );
    let gap = 20.0;
    let total = galley.size().x + gap + MASCOT;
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
    let mascot_box = Rect::from_min_size(
        Pos2::new(left + title_width + gap, row.top()),
        Vec2::new(MASCOT, MASCOT / 2.0),
    );
    mascot::paint(ui, mascot_box, state, resp.id.with("ferris"));
}
