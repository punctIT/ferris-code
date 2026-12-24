use eframe::egui::Ui;

use crate::ui::icons::Icon;
use crate::ui::theme::color;
use crate::ui::widgets::Button;
use crate::views::popups::dialogs::{Choice, answers, heading, meaning};

pub(in crate::views::popups::dialogs) fn ask(
    ui: &mut Ui,
    title: &str,
    is_aside: bool,
) -> Option<Choice> {
    let (question, what) = if is_aside {
        (
            "Delete this side chat?",
            format!("“{title}” will be gone for good. The main chat stays as it is."),
        )
    } else {
        (
            "Delete this session?",
            format!(
                "“{title}” and its whole conversation will be gone for good. The files in your project stay as they are."
            ),
        )
    };
    heading(ui, Icon::Trash, color::red(), question);
    ui.add_space(8.0);
    meaning(ui, &what);
    answers(ui, |ui, size| {
        Button::danger("Delete").size(size).show(ui).clicked()
    })
}
