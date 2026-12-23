use eframe::egui::Ui;

use crate::ui::icons::Icon;
use crate::ui::theme::color;
use crate::ui::widgets::Button;
use crate::views::popups::dialogs::{Choice, answers, heading, meaning};

pub(in crate::views::popups::dialogs) fn ask(
    ui: &mut Ui,
    files: u32,
    more_after: bool,
) -> Option<Choice> {
    heading(ui, Icon::Undo, color::accent_text(), "Undo these changes?");
    ui.add_space(8.0);
    let mut what = match files {
        1 => "The file goes back to how it was before this answer.".to_owned(),
        files => format!("The {files} files go back to how they were before this answer."),
    };
    if more_after {
        what += " Changes made after it are undone too.";
    }
    what += " What commands did stays.";
    meaning(ui, &what);
    answers(ui, |ui, size| {
        Button::accent("Undo changes").size(size).show(ui).clicked()
    })
}
