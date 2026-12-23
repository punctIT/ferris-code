use eframe::egui::{Id, Ui};

use crate::ui::icons::Icon;
use crate::ui::theme::color;
use crate::ui::widgets::{self, Button, TextField};
use crate::views::popups::dialogs::{Choice, answers, heading};

const LONGEST: usize = 120;

pub(in crate::views::popups::dialogs) fn ask(
    ui: &mut Ui,
    title: &mut String,
    focus: &mut bool,
) -> Option<Choice> {
    heading(ui, Icon::Pencil, color::accent_text(), "Rename session");
    ui.add_space(18.0);
    let field = TextField::new("Name")
        .id(Id::unique("rename-session"))
        .longest(LONGEST)
        .select_all(std::mem::take(focus))
        .show(ui, title);
    let ready = !title.trim().is_empty();
    let entered = widgets::submitted(ui, &field);
    answers(ui, |ui, size| {
        let clicked = Button::accent("Rename")
            .enabled(ready)
            .size(size)
            .show(ui)
            .clicked();
        (clicked || entered) && ready
    })
}
