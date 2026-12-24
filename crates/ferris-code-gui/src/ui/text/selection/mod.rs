mod menu;
mod rows;
#[cfg(test)]
mod tests;
mod zone;

use std::sync::Arc;

use eframe::egui::text_selection::LabelSelectionState;
use eframe::egui::{
    Color32, Context, Galley, Id, InputState, Label, Plugin, PointerButton, Pos2, RawInput, Rect,
    Response, Role, Sense, Stroke, Ui, ViewportId, WidgetInfo,
};

pub use menu::{CopyMenu, close_menu, menu, offer};
pub use rows::rows;
pub use zone::zone;

use crate::ui::text::selection::zone::Zone;
use crate::ui::theme::color;

#[derive(Default)]
struct Selection {
    zones: Vec<Zone>,
    drawn: Vec<Zone>,
    current: Option<Id>,
    began: Option<Id>,
    only_clicked: bool,
    has_words: bool,
    asked: Option<Pos2>,
    menu: Option<CopyMenu>,
}

impl Plugin for Selection {
    fn debug_name(&self) -> &'static str {
        "Selection"
    }

    fn input_hook(&mut self, ctx: &Context, input: &mut RawInput) {
        if input.viewport_id == ViewportId::ROOT {
            self.take_right_clicks(ctx, &mut input.events);
        }
    }

    fn on_begin_pass(&mut self, ui: &mut Ui) {
        if ui.ctx().viewport_id() != ViewportId::ROOT {
            return;
        }
        self.zones = std::mem::take(&mut self.drawn);
        self.current = None;
        if let Some(menu) = self.menu.as_mut().filter(|menu| menu.is_new) {
            menu.offers.clear();
        }
        let pressed = ui.input(|i| i.pointer.any_pressed().then(|| i.pointer.interact_pos()));
        if let Some(at) = pressed {
            self.began = at.and_then(|at| self.zone_at(ui.ctx(), at));
            self.only_clicked = false;
            self.has_words = false;
        }
        self.only_clicked |= ui.input(clicks_once);
    }

    fn on_end_pass(&mut self, ui: &mut Ui) {
        if ui.ctx().viewport_id() != ViewportId::ROOT {
            return;
        }
        let pulled = ui.input(|i| i.pointer.primary_released()) && !self.only_clicked;
        self.has_words |= pulled && has_selection(ui.ctx());
        self.answer_right_click(ui);
    }
}

fn clicks_once(i: &InputState) -> bool {
    let (pointer, button) = (&i.pointer, PointerButton::Primary);
    let more = pointer.button_double_clicked(button) || pointer.button_triple_clicked(button);
    pointer.button_clicked(button) && !more && !i.modifiers.shift
}

fn with<R>(ctx: &Context, act: impl FnOnce(&mut Selection) -> R) -> R {
    act(&mut ctx.plugin_or_default::<Selection>().lock())
}

fn has_selection(ctx: &Context) -> bool {
    ctx.plugin::<LabelSelectionState>().lock().has_selection()
}

pub fn is_held(ctx: &Context) -> bool {
    let selected = has_selection(ctx);
    let held = |i: &InputState| i.pointer.any_down() || i.pointer.any_released();
    selected && (ctx.input(held) || with(ctx, |selection| selection.has_words))
}

pub fn is_needed(ui: &Ui, area: Rect) -> bool {
    ui.is_rect_visible(area) || is_held(ui.ctx())
}

pub fn label(ui: &mut Ui, label: Label) -> Response {
    let (at, galley, response) = place(ui, label);
    show(ui, &response, at, galley, color::text());
    response
}

pub fn place(ui: &mut Ui, label: Label) -> (Pos2, Arc<Galley>, Response) {
    let (at, galley, response) = label.selectable(true).layout_in_ui(ui);
    let text = response.rect;
    let line = text.with_max_x(text.right().max(ui.max_rect().right()));
    let response = ui.interact(line, response.id, response.sense);
    response.widget_info(|| WidgetInfo::labeled(Role::Label, true, galley.text()));
    (at, galley, response)
}

pub fn words(
    ui: &mut Ui,
    id: Id,
    area: Rect,
    at: Pos2,
    galley: Arc<Galley>,
    tint: Color32,
) -> Response {
    let sense = if ui.input(|i| i.has_touch_screen()) {
        Sense::click()
    } else {
        Sense::click_and_drag()
    };
    let response = ui.interact(area, id, sense - Sense::FOCUSABLE);
    response.widget_info(|| WidgetInfo::labeled(Role::Label, true, galley.text()));
    show(ui, &response, at, galley, tint);
    response
}

pub fn show(ui: &mut Ui, response: &Response, at: Pos2, galley: Arc<Galley>, tint: Color32) {
    let visible = ui.is_rect_visible(response.rect);
    if !visible && !is_held(ui.ctx()) {
        return;
    }
    if zone::is_elsewhere(ui.ctx()) {
        ui.painter().galley(at, galley, tint);
        return;
    }
    let clip = ui.clip_rect();
    if !visible {
        ui.set_clip_rect(Rect::NOTHING);
    }
    LabelSelectionState::label_text_selection(ui, response, at, galley, tint, Stroke::NONE);
    ui.set_clip_rect(clip);
}
