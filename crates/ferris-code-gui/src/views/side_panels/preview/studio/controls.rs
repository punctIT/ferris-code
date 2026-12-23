use eframe::egui::{Align, Label, Layout, Rect, RichText, Sense, Stroke, Ui, UiBuilder, vec2};

use crate::state::side_panels::studio::Board;
use crate::state::side_panels::studio::stage::{Screen, Zoom};
use crate::ui::icons::Icon;
use crate::ui::theme::{self, color};
use crate::ui::widgets::IconButton;

pub(super) const BAR: f32 = 42.0;

pub(super) fn controls(ui: &mut Ui, board: &mut Board, bar: Rect) {
    let line = Stroke::new(1.0, color::border());
    ui.painter().hline(bar.x_range(), bar.top() + 0.5, line);
    let place = UiBuilder::new()
        .id_salt("studio-bar")
        .max_rect(bar.shrink2(vec2(8.0, 0.0)))
        .layout(Layout::left_to_right(Align::Center));
    let inside = &mut ui.new_child(place);
    inside.spacing_mut().item_spacing.x = 2.0;
    screens(inside, board);
    inside.with_layout(Layout::right_to_left(Align::Center), |ui| zoom(ui, board));
    ui.allocate_rect(bar, Sense::hover());
}

fn screens(ui: &mut Ui, board: &mut Board) {
    let Some((_, design)) = board.focused() else {
        return;
    };
    let now = Screen::of(design.width());
    for screen in Screen::ALL {
        let icon = match screen {
            Screen::Computer => Icon::Screen,
            Screen::Tablet => Icon::Tablet,
            Screen::Phone => Icon::Phone,
        };
        let button = IconButton::new(icon, screen.name()).size(30.0, 16.0);
        let is_on = now == screen;
        if ui.add(button.active(is_on)).clicked() && !is_on {
            board.fit(screen);
        }
    }
}

fn zoom(ui: &mut Ui, board: &mut Board) {
    let button = |ui: &mut Ui, icon, label| {
        let button = IconButton::new(icon, label).size(30.0, 15.0);
        ui.add(button).clicked()
    };
    if button(ui, Icon::Fit, "Show all pages") {
        board.zoom(Zoom::All);
    }
    if button(ui, Icon::Plus, "Zoom in") {
        board.zoom(Zoom::In);
    }
    let percent = board.zoom.map(|zoom| format!("{:.0}%", zoom * 100.0));
    let percent = RichText::new(percent.unwrap_or_default())
        .font(theme::mono(12.0))
        .color(color::muted());
    ui.add_sized(vec2(42.0, 20.0), Label::new(percent).selectable(false));
    if button(ui, Icon::Minus, "Zoom out") {
        board.zoom(Zoom::Out);
    }
}
