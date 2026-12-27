use eframe::egui::{CursorIcon, Id, Rect, Role, Sense, Ui, Vec2, WidgetInfo, pos2};

use crate::ui::icons::{self, Icon};
use crate::ui::theme::color;

const SIDE: f32 = 18.0;
const FROM_LEFT: f32 = 13.0;
const DOT: f32 = 3.0;

pub struct Plus {
    pub zone: Id,
    pub line: usize,
    pub was_sent: bool,
    pub says_what_it_does: bool,
}

pub enum Pressed {
    Here,
    Pulled { started: bool, y: f32 },
}

pub fn id(zone: Id) -> Id {
    zone.with("plus")
}

pub fn plus(ui: &Ui, row: Rect, gutter: f32, place: Plus) -> Option<Pressed> {
    let button = id(place.zone);
    let at = pos2(row.left() + FROM_LEFT, row.center().y);
    let pulled_from = ui.data(|data| data.get_temp::<usize>(button));
    let is_pulled = ui.ctx().is_being_dragged(button);
    let is_it = match is_pulled {
        true => pulled_from == Some(place.line),
        false => ui.rect_contains_pointer(row),
    };
    if !is_it {
        if place.was_sent {
            ui.painter().circle_filled(at, DOT, color::accent());
        }
        return None;
    }
    let around = row.with_max_x(row.left() + gutter);
    let press = ui.interact(around, button, Sense::click_and_drag());
    let label = format!("Write to the agent about line {}", place.line + 1);
    press.widget_info(|| WidgetInfo::labeled(Role::Button, true, &label));
    let fill = if press.hovered() || is_pulled {
        color::accent_hover()
    } else {
        color::accent()
    };
    let square = Rect::from_center_size(at, Vec2::splat(SIDE));
    ui.painter().rect_filled(square, 6, fill);
    let mark = Rect::from_center_size(at, Vec2::splat(SIDE * 0.62));
    icons::paint(ui.painter(), mark, Icon::Plus, color::on_accent());
    let started = press.drag_started();
    let is_held = ui.input(|input| input.pointer.any_down() && !input.pointer.any_pressed());
    if !is_held {
        ui.data_mut(|data| data.insert_temp(button, place.line));
    }
    let pulled = press.dragged().then(|| press.interact_pointer_pos());
    let clicked = press.clicked();
    let hover = press.on_hover_cursor(CursorIcon::PointingHand);
    if place.says_what_it_does && !is_pulled {
        hover.on_hover_text("Write to the agent about this line");
    }
    match pulled.flatten() {
        Some(pointer) => Some(Pressed::Pulled {
            started,
            y: pointer.y,
        }),
        None => clicked.then_some(Pressed::Here),
    }
}
