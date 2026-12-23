use eframe::egui::Color32;

use common::{ToolCall, ToolStatus};

use crate::ui::icons::Icon;
use crate::ui::theme::color;

pub(in crate::views) struct Words<'a> {
    pub(in crate::views) text: &'a str,
    pub(in crate::views) tint: Color32,
    pub(in crate::views) mark: Option<Icon>,
}

pub(in crate::views) fn words(plan: &ToolCall) -> Words<'_> {
    let (text, tint, mark) = match plan.status {
        ToolStatus::Waiting | ToolStatus::Running => ("Waiting for you", color::yellow(), None),
        ToolStatus::Passed => ("Approved", color::green(), Some(Icon::Check)),
        ToolStatus::Denied | ToolStatus::Failed => {
            let note = plan.note.as_deref().unwrap_or("Not approved");
            (note, color::muted(), None)
        }
    };
    Words { text, tint, mark }
}
