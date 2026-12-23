use eframe::egui::Color32;

use common::{ToolCall, ToolStatus};

use crate::ui::icons::Icon;
use crate::ui::theme::color;

pub(super) struct Words<'a> {
    pub(super) text: &'a str,
    pub(super) tint: Color32,
    pub(super) mark: Option<Icon>,
}

pub(super) fn words(plan: &ToolCall) -> Words<'_> {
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
