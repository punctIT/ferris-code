use eframe::egui::Ui;

use common::ToolCall;

use crate::state::{Action, PlanId, PreviewKind};
use crate::ui::icons::Icon;
use crate::ui::theme::color;
use crate::views::ViewContext;
use crate::views::session::conversation::cards::reference::{Reference, card, state};
use crate::views::shared::content::plans::words;

const AROUND: f32 = 8.0;

pub(in crate::views::session::conversation) fn plan_card(
    ui: &mut Ui,
    cx: &mut ViewContext<'_>,
    id: PlanId,
    call: &ToolCall,
) {
    let words = words(call);
    let row = Reference {
        icon: Some((Icon::List, color::blue())),
        title: &call.target,
        about: "Plan",
        label: format!("Plan {}, {}", call.target, words.text),
    };
    ui.add_space(AROUND);
    card(ui, |ui| {
        let clicked = row.show(ui, |p, end| {
            state(p, end, words.text, words.tint, words.mark)
        });
        if clicked {
            cx.act(Action::OpenPreview(PreviewKind::Plan(id)));
        }
    });
    ui.add_space(AROUND);
}
