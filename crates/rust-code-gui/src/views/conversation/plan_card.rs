use eframe::egui::{Align, Color32, Frame, Layout, Margin, RichText, Sense, Stroke, Ui, Vec2};

use common::{ToolCall, ToolStatus};

use crate::ui::icons::{self, Icon};
use crate::ui::theme::{self, color};
use crate::views::ViewContext;
use crate::views::conversation::answer_text::answer_text;

const AROUND: f32 = 10.0;

pub(super) fn plan_card(ui: &mut Ui, cx: &mut ViewContext<'_>, call: &ToolCall, plan: &str) {
    ui.add_space(AROUND);
    Frame::new()
        .fill(color::tasks_bg())
        .stroke(Stroke::new(1.0, color::input_border()))
        .corner_radius(12)
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.spacing_mut().item_spacing.y = 0.0;
            Frame::new()
                .inner_margin(Margin::symmetric(16, 10))
                .show(ui, |ui| title(ui, call));
            let line = ui.available_rect_before_wrap();
            let stroke = Stroke::new(1.0, color::border());
            ui.painter().hline(line.x_range(), line.top(), stroke);
            Frame::new()
                .inner_margin(Margin::symmetric(18, 16))
                .show(ui, |ui| answer_text(ui, cx, plan));
        });
    ui.add_space(AROUND);
}

fn title(ui: &mut Ui, call: &ToolCall) {
    ui.horizontal(|ui| {
        ui.set_min_height(22.0);
        ui.spacing_mut().item_spacing.x = 10.0;
        mark(ui, Icon::List, color::blue());
        let name = RichText::new("Plan")
            .font(theme::medium(14.0))
            .color(color::text());
        ui.label(name);
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            let (text, tint) = settled(call);
            let text = RichText::new(text).font(theme::sans(12.5)).color(tint);
            ui.label(text);
            if call.status == ToolStatus::Passed {
                mark(ui, Icon::Check, tint);
            }
        });
    });
}

fn mark(ui: &mut Ui, icon: Icon, tint: Color32) {
    let (area, _) = ui.allocate_exact_size(Vec2::splat(16.0), Sense::hover());
    icons::paint(ui.painter(), area, icon, tint);
}

fn settled(call: &ToolCall) -> (&str, Color32) {
    match call.status {
        ToolStatus::Waiting | ToolStatus::Running => ("Waiting for you", color::yellow()),
        ToolStatus::Passed => ("Approved", color::green()),
        ToolStatus::Denied | ToolStatus::Failed => {
            let note = call.note.as_deref();
            (note.unwrap_or("Not approved"), color::muted())
        }
    }
}
