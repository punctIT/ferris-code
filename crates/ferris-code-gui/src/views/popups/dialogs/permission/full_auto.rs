use eframe::egui::Ui;

use crate::ui::icons::Icon;
use crate::ui::theme::color;
use crate::ui::widgets::Button;
use crate::views::popups::dialogs::permission::abilities::ability;
use crate::views::popups::dialogs::{Choice, answers, heading, meaning};

const MEANING: &str = "The agent works to the end without asking you anything. A wrong command can delete files, so use it where you can get your work back.";

const ABILITIES: [(Icon, &str); 5] = [
    (Icon::Pencil, "Change files"),
    (Icon::Terminal, "Run any command"),
    (Icon::Folder, "Work outside the project folder"),
    (Icon::Key, "Read files that may hold passwords"),
    (Icon::Globe, "Open sites and use MCP servers"),
];

pub(in crate::views::popups::dialogs) fn ask(ui: &mut Ui) -> Option<Choice> {
    heading(ui, Icon::Bolt, color::yellow(), "Turn on full auto?");
    ui.add_space(6.0);
    meaning(ui, MEANING);
    ui.add_space(18.0);
    for (icon, what) in ABILITIES {
        ability(ui, icon, what, "without asking");
    }
    answers(ui, |ui, size| {
        Button::accent("Turn it on").size(size).show(ui).clicked()
    })
}
