use eframe::egui::Ui;

use common::{ToolCall, ToolStatus};

use crate::state::Action;
use crate::state::site::host_of;
use crate::ui::icons::Icon;
use crate::ui::theme::color;
use crate::views::ViewContext;
use crate::views::conversation::reference::{Reference, card, state};

const AROUND: f32 = 8.0;

pub(super) fn page_card(ui: &mut Ui, cx: &mut ViewContext<'_>, call: &ToolCall) {
    let host = host_of(&call.target);
    let (text, tint) = match call.status {
        ToolStatus::Waiting => ("Waiting for you", color::yellow()),
        ToolStatus::Running => ("Opening", color::secondary()),
        ToolStatus::Passed => ("", color::muted()),
        ToolStatus::Denied => ("Not allowed", color::muted()),
        ToolStatus::Failed => ("Failed", color::red()),
    };
    let row = Reference {
        icon: Some((Icon::Globe, color::blue())),
        title: host.as_deref().unwrap_or("Web page"),
        about: &call.target,
        label: format!("Web page {} {text}", call.target),
    };
    ui.add_space(AROUND);
    card(ui, |ui| {
        let clicked = row.show(ui, |p, end| state(p, end, text, tint, None));
        if clicked {
            cx.act(Action::OpenLink(call.target.clone()));
        }
    });
    ui.add_space(AROUND);
}
