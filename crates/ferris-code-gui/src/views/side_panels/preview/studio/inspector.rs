use eframe::egui::{
    Align, Color32, DragValue, Id, Layout, RichText, Stroke, Ui, color_picker, vec2,
};

use crate::state::Action;
use crate::state::side_panels::studio::design::{Design, Rule};
use crate::state::side_panels::studio::stage::Picked;
use crate::ui::icons::Icon;
use crate::ui::theme::{self, color};
use crate::ui::widgets::{IconButton, TextField};

const SIDE: f32 = 12.0;
const ROW: f32 = 30.0;
const BIGGEST: f32 = 400.0;

pub(super) fn inspector(
    ui: &mut Ui,
    design: &mut Design,
    path: &str,
    asked: &mut Option<Action>,
) -> f32 {
    let area = ui.max_rect();
    let line = Stroke::new(1.0, color::border());
    ui.painter().hline(area.x_range(), area.top() + 0.5, line);
    let inside = area.shrink2(vec2(SIDE, 0.0));
    let builder = eframe::egui::UiBuilder::new().max_rect(inside);
    let shown = ui.scope_builder(builder, |ui| {
        ui.spacing_mut().item_spacing = vec2(10.0, 6.0);
        ui.add_space(6.0);
        steps(ui, design, path, asked);
        words(ui, design);
        look(ui, design);
        ui.add_space(8.0);
    });
    shown.response.rect.height()
}

fn steps(ui: &mut Ui, design: &mut Design, path: &str, asked: &mut Option<Action>) {
    let now = ui.input(|input| input.time);
    let Some(name) = design.chosen.as_ref().map(|chosen| chosen.name.clone()) else {
        return;
    };
    ui.horizontal(|ui| {
        ui.set_height(ROW);
        let name = RichText::new(format!("<{name}>"))
            .font(theme::mono(12.5))
            .color(color::text());
        ui.label(name);
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.spacing_mut().item_spacing.x = 2.0;
            let button = |ui: &mut Ui, icon, label| {
                let button = IconButton::new(icon, label).size(28.0, 15.0);
                ui.add(button).clicked()
            };
            if button(ui, Icon::Close, "Done") {
                design.leave();
            }
            if button(ui, Icon::Chat, "Tell the agent about this part") {
                *asked = design.about_the_chosen(path).map(Action::Write);
            }
            if !design.can_move() {
                return;
            }
            if button(ui, Icon::Trash, "Delete") {
                design.remove(now);
            }
            if button(ui, Icon::Copy, "Make a copy") {
                design.copy(now);
            }
            if button(ui, Icon::ArrowDown, "Move after the next part") {
                design.shift(now, false);
            }
            if button(ui, Icon::ArrowUp, "Move before the part above") {
                design.shift(now, true);
            }
            if button(ui, Icon::Around, "Choose the part around it") {
                design.choose_around();
            }
        });
    });
}

fn words(ui: &mut Ui, design: &mut Design) {
    let Some(before) = design.words().map(str::to_owned) else {
        return;
    };
    let now = ui.input(|input| input.time);
    let mut words = before.clone();
    let field = TextField::new("Text")
        .font(theme::sans(13.5))
        .height(32.0)
        .id(Id::unique("studio-words"));
    field.show(ui, &mut words);
    if words != before {
        design.reword(now, &words);
    }
}

fn look(ui: &mut Ui, design: &mut Design) {
    let Some(look) = design.chosen.as_ref().map(|chosen| chosen.look.clone()) else {
        return;
    };
    let now = ui.input(|input| input.time);
    let mut rule = None;
    ui.spacing_mut().interact_size = vec2(44.0, 26.0);
    let quiet = &mut ui.visuals_mut().widgets.inactive;
    quiet.weak_bg_fill = color::bg();
    quiet.bg_stroke = Stroke::new(1.0, color::input_border());
    ui.horizontal(|ui| {
        if let Some(new) = paint(ui, "Text", look.color) {
            rule = Some(Rule::Color(new));
        }
        if let Some(new) = paint(ui, "Background", look.back) {
            rule = Some(Rule::Back(new));
        }
        sides(ui, &look, &mut rule);
    });
    ui.horizontal(|ui| {
        for (name, value, least, change) in [
            ("Size", look.size, 6.0, Rule::Size as fn(f32) -> Rule),
            ("Space inside", look.padding, 0.0, Rule::Padding),
            ("Corners", look.corners, 0.0, Rule::Corners),
        ] {
            if let Some(new) = number(ui, name, value, least) {
                rule = Some(change(new));
            }
        }
    });
    if let Some(rule) = rule {
        design.restyle(now, rule);
    }
}

fn named<R>(ui: &mut Ui, name: &str, add: impl FnOnce(&mut Ui) -> R) -> R {
    let name = RichText::new(name)
        .font(theme::sans(12.5))
        .color(color::muted());
    let row = ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 6.0;
        ui.label(name);
        add(ui)
    });
    row.inner
}

fn paint(ui: &mut Ui, name: &str, [r, g, b, a]: [u8; 4]) -> Option<Color32> {
    let before = if a == 0 {
        Color32::WHITE
    } else {
        Color32::from_rgb(r, g, b)
    };
    let mut new = before;
    named(ui, name, |ui| {
        color_picker::color_edit_button_srgba(ui, &mut new, color_picker::Alpha::Opaque)
    });
    (new != before).then_some(new)
}

fn number(ui: &mut Ui, name: &str, value: f32, least: f32) -> Option<f32> {
    let before = value.round();
    let mut new = before;
    named(ui, name, |ui| {
        let value = DragValue::new(&mut new)
            .range(least..=BIGGEST)
            .speed(0.3)
            .max_decimals(0);
        ui.add(value)
    });
    (new != before).then_some(new)
}

fn sides(ui: &mut Ui, look: &Picked, rule: &mut Option<Rule>) {
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 2.0;
        let button = |ui: &mut Ui, icon, label, is_on| {
            let button = IconButton::new(icon, label).size(28.0, 15.0);
            ui.add(button.active(is_on)).clicked()
        };
        let is_bold = look.weight >= 600.0;
        if button(ui, Icon::Bold, "Bold", is_bold) {
            *rule = Some(Rule::Bold(!is_bold));
        }
        for (icon, label, side) in [
            (Icon::AlignLeft, "To the left", "left"),
            (Icon::AlignCenter, "In the middle", "center"),
            (Icon::AlignRight, "To the right", "right"),
        ] {
            let is_on = look.align == side || (side == "left" && look.align == "start");
            if button(ui, icon, label, is_on) {
                *rule = Some(Rule::Align(side));
            }
        }
    });
}
