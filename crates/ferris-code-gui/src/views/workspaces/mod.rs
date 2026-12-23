mod card;
mod head;
mod menu;

use eframe::egui::{Align, Layout, RichText, ScrollArea, Sense, Ui, Vec2, vec2};

use crate::state::{Action, Pick};
use crate::ui::theme::{self, color};
use crate::ui::widgets::{self, Button};
use crate::views::ViewContext;
use crate::views::frame::connection;
use crate::views::workspaces::card::Card;

const COLUMN: f32 = 760.0;
const SIDES: f32 = 24.0;
const HEADING: f32 = 40.0;
const BETWEEN: f32 = 10.0;

pub fn show(ui: &mut Ui, cx: &mut ViewContext<'_>) {
    ScrollArea::vertical()
        .id_salt("workspaces")
        .auto_shrink([false, false])
        .show(ui, |ui| {
            let column = COLUMN.min(ui.available_width() - 2.0 * SIDES);
            widgets::centered(ui, column, |ui| {
                ui.spacing_mut().item_spacing.y = 0.0;
                ui.add_space(26.0);
                heading(ui, cx);
                ui.add_space(18.0);
                list(ui, cx);
                ui.add_space(SIDES);
            });
        });
}

fn heading(ui: &mut Ui, cx: &mut ViewContext<'_>) {
    let size = vec2(ui.available_width(), HEADING);
    ui.allocate_ui_with_layout(size, Layout::right_to_left(Align::Center), |ui| {
        if Button::accent("Open folder…").show(ui).clicked() {
            cx.act(Action::Browse(Pick::Workspace));
        }
        ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
            let title = RichText::new("Workspaces").font(theme::medium(24.0));
            ui.label(title.color(color::text()));
        });
    });
}

fn list(ui: &mut Ui, cx: &mut ViewContext<'_>) {
    let store = cx.store;
    let Some(workspaces) = &store.workspaces else {
        waiting(ui, cx);
        return;
    };
    if workspaces.is_empty() {
        let none = RichText::new("none").font(theme::sans(13.5));
        ui.label(none.color(color::muted()));
    }
    for info in workspaces {
        let sessions = info.sessions.iter();
        let card = Card {
            info,
            sessions: sessions.filter_map(|id| store.session(*id)).collect(),
        };
        card.show(ui, cx);
        ui.add_space(BETWEEN);
    }
}

fn waiting(ui: &mut Ui, cx: &ViewContext<'_>) {
    let shimmer = connection::shimmer(cx, 0.0);
    for _ in 0..3 {
        let size = Vec2::new(ui.available_width(), head::HEIGHT);
        let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
        shimmer.bar(ui.painter(), rect);
        ui.add_space(BETWEEN);
    }
}
