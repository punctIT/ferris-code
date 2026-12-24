pub(in crate::views::side_panels::preview) mod agent;

use eframe::egui::{Align2, ScrollArea, Sense, Ui, UiBuilder, pos2, vec2};

use common::Subagent;

use crate::state::store::OpenSession;
use crate::ui::theme::{self, color};
use crate::views::ViewContext;
use crate::views::shared::agents::row;
use crate::views::side_panels::details::parts::entry::HEIGHT;
use crate::views::side_panels::preview::note;

const SIDE: f32 = 8.0;

pub(in crate::views::side_panels::preview) fn agents(
    ui: &mut Ui,
    cx: &mut ViewContext<'_>,
    open: &OpenSession,
) {
    let agents = open.agents();
    if agents.is_empty() {
        note(ui, "None");
        return;
    }
    let (over, going): (Vec<_>, Vec<_>) = agents.iter().partition(|agent| agent.state.is_over());
    ScrollArea::vertical()
        .id_salt(("all-agents", open.summary.id.0))
        .auto_shrink(false)
        .show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            group(ui, cx, "At work", &going);
            group(ui, cx, "Finished", &over);
            ui.add_space(SIDE);
        });
}

fn group(ui: &mut Ui, cx: &mut ViewContext<'_>, title: &str, agents: &[&Subagent]) {
    if agents.is_empty() {
        return;
    }
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 42.0), Sense::hover());
    let middle = rect.center().y + 3.0;
    let p = ui.painter();
    let left = pos2(rect.left() + 2.0 * SIDE, middle);
    let font = theme::medium(14.0);
    p.text(left, Align2::LEFT_CENTER, title, font, color::text());
    let right = pos2(rect.right() - 2.0 * SIDE, middle);
    let font = theme::mono(12.5);
    p.text(
        right,
        Align2::RIGHT_CENTER,
        agents.len(),
        font,
        color::muted(),
    );
    for agent in agents {
        let size = vec2(ui.available_width(), HEIGHT);
        let (place, _) = ui.allocate_exact_size(size, Sense::hover());
        let place = UiBuilder::new().max_rect(place.shrink2(vec2(SIDE, 0.0)));
        ui.scope_builder(place, |ui| row(ui, cx, agent));
    }
}
