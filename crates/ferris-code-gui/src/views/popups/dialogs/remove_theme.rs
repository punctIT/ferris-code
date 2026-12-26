use eframe::egui::Ui;

use crate::ui::icons::Icon;
use crate::ui::theme::color;
use crate::ui::widgets::Button;
use crate::views::popups::dialogs::{Choice, answers, heading, meaning};

pub(super) fn ask(ui: &mut Ui, name: &str) -> Option<Choice> {
    heading(ui, Icon::Trash, color::red(), "Remove this theme?");
    ui.add_space(8.0);
    let what = format!("The folder of “{name}” is deleted from the themes of ferris-code.");
    meaning(ui, &what);
    answers(ui, |ui, size| {
        Button::danger("Remove").size(size).show(ui).clicked()
    })
}
