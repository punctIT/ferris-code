use eframe::egui::Ui;

use crate::ui::icons::Icon;
use crate::ui::theme::color;
use crate::ui::widgets::Button;
use crate::views::popups::dialogs::{Choice, answers, heading, meaning};

pub(in crate::views::popups::dialogs) fn ask(ui: &mut Ui, title: &str) -> Option<Choice> {
    heading(ui, Icon::Trash, color::red(), "Delete this session?");
    ui.add_space(8.0);
    let what = format!(
        "“{title}” and its whole conversation will be gone for good. The files in your project stay as they are."
    );
    meaning(ui, &what);
    answers(ui, |ui, size| {
        Button::danger("Delete").size(size).show(ui).clicked()
    })
}
