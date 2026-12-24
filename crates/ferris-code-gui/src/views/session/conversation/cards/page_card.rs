use eframe::egui::Ui;

use common::{ToolCall, ToolStatus};

use crate::state::Action;
use crate::state::side_panels::preview::site::{host_of, is_web};
use crate::ui::icons::Icon;
use crate::ui::theme::color;
use crate::views::ViewContext;
use crate::views::session::conversation::cards::reference::{Reference, card, state};
use crate::views::shared::content::files::icon_of;

const AROUND: f32 = 8.0;

pub(in crate::views::session::conversation) fn page_card(
    ui: &mut Ui,
    cx: &mut ViewContext<'_>,
    call: &ToolCall,
) {
    let is_site = is_web(&call.target);
    let name = if is_site {
        host_of(&call.target)
    } else {
        call.target.rsplit(['/', '\\']).next().map(str::to_owned)
    };
    let (text, tint) = match call.status {
        ToolStatus::Waiting => ("Waiting for you", color::yellow()),
        ToolStatus::Running => ("Opening", color::secondary()),
        ToolStatus::Passed => ("", color::muted()),
        ToolStatus::Denied => ("Not allowed", color::muted()),
        ToolStatus::Failed => ("Failed", color::red()),
    };
    let (icon, what) = if is_site {
        (Icon::Globe, "Web page")
    } else {
        (icon_of(&call.target), "File")
    };
    let row = Reference {
        icon: Some((icon, color::blue())),
        title: name.as_deref().unwrap_or("Web page"),
        about: &call.target,
        label: format!("{what} {} {text}", call.target),
    };
    ui.add_space(AROUND);
    card(ui, |ui| {
        let clicked = row.show(ui, |p, end| state(p, end, text, tint, None));
        if clicked {
            let target = call.target.clone();
            cx.act(if is_site {
                Action::OpenLink(target)
            } else if call.status == ToolStatus::Passed {
                Action::OpenAnywhere(target)
            } else {
                Action::ShowFile(target)
            });
        }
    });
    ui.add_space(AROUND);
}
