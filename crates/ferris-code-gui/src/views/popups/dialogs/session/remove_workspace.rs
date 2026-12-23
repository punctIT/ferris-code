use eframe::egui::Ui;

use crate::ui::icons::Icon;
use crate::ui::theme::color;
use crate::ui::widgets::Button;
use crate::views::popups::dialogs::session::delete_group::stopped;
use crate::views::popups::dialogs::{Choice, answers, heading, meaning};

pub(in crate::views::popups::dialogs) fn ask(
    ui: &mut Ui,
    name: &str,
    sessions: usize,
    at_work: usize,
) -> Option<Choice> {
    heading(ui, Icon::Trash, color::red(), "Remove this workspace?");
    ui.add_space(8.0);
    meaning(ui, &what(name, sessions, at_work));
    answers(ui, |ui, size| {
        Button::danger("Remove").size(size).show(ui).clicked()
    })
}

fn what(name: &str, sessions: usize, at_work: usize) -> String {
    let its = match sessions {
        1 => "Its session and the whole conversation".to_owned(),
        n => format!("Its {n} sessions and their whole conversations"),
    };
    format!(
        "“{name}” leaves the list. {its} will be gone for good. The files in the folder stay as they are.{}",
        stopped(at_work)
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_says_what_goes_and_what_stays() {
        let one = what("lab/", 1, 0);
        assert!(one.contains("Its session and the whole") && one.ends_with("they are."));
        let more = what("lab/", 4, 2);
        assert!(more.contains("Its 4 sessions") && more.contains("2 of them are still at work"));
    }
}
