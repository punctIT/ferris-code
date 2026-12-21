pub mod blocks;
pub mod composer;
pub mod conversation;
pub mod details;
pub mod empty;
pub mod preview;
pub mod search;
pub mod settings;
pub mod sidebar;
pub mod titlebar;

use eframe::egui::{
    Align, Align2, Frame, Layout, Margin, Pos2, Rect, Response, Stroke, Ui, UiBuilder, Vec2, pos2,
    vec2,
};

use crate::state::{Action, UiState};
use crate::store::Store;
use crate::theme::{self, color};
use crate::widgets;

pub struct Ctx<'a> {
    pub store: &'a Store,
    pub state: &'a mut UiState,
    pub actions: &'a mut Vec<Action>,
    pub time: f64,
}

impl Ctx<'_> {
    pub fn act(&mut self, action: Action) {
        self.actions.push(action);
    }
}

pub fn centered<R>(ui: &mut Ui, max_width: f32, add: impl FnOnce(&mut Ui) -> R) -> R {
    let outer = ui.available_rect_before_wrap();
    let width = outer.width().min(max_width).max(0.0);
    let rect = Rect::from_min_size(
        pos2(outer.center().x - width / 2.0, outer.top()),
        vec2(width, outer.height().max(0.0)),
    );
    ui.scope_builder(
        UiBuilder::new()
            .max_rect(rect)
            .layout(Layout::top_down(Align::Min)),
        |ui| {
            ui.set_width(width);
            add(ui)
        },
    )
    .inner
}

pub fn popup_frame() -> Frame {
    Frame::new()
        .fill(color::SURFACE)
        .stroke(Stroke::new(1.0, color::INPUT_BORDER))
        .corner_radius(12)
        .inner_margin(Margin::same(6))
        .shadow(eframe::egui::Shadow {
            offset: [0, 16],
            blur: 44,
            spread: 0,
            color: eframe::egui::Color32::from_black_alpha(150),
        })
}

pub fn menu_item(ui: &mut Ui, text: &str, note: Option<&str>) -> Response {
    widgets::row(ui, 36.0, text, |p, rect, _| {
        p.text(
            Pos2::new(rect.left() + 10.0, rect.center().y),
            Align2::LEFT_CENTER,
            text,
            theme::sans(13.5),
            color::TEXT,
        );
        if let Some(note) = note {
            p.text(
                Pos2::new(rect.right() - 10.0, rect.center().y),
                Align2::RIGHT_CENTER,
                note,
                theme::mono(11.5),
                color::MUTED,
            );
        }
    })
}

pub fn gap(ui: &mut Ui, height: f32) {
    ui.allocate_exact_size(Vec2::new(0.0, height), eframe::egui::Sense::hover());
}
