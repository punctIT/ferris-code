use eframe::egui::Ui;

use crate::ui::icons::Icon;
use crate::ui::theme::color;
use crate::ui::widgets::Button;
use crate::views::popups::dialogs::{Choice, answers, heading, meaning};

pub(in crate::views::popups::dialogs) fn ask(
    ui: &mut Ui,
    name: &str,
    sessions: usize,
    at_work: usize,
    pinned_stay: bool,
) -> Option<Choice> {
    let (question, answer) = if sessions == 1 {
        ("Delete this session?", "Delete")
    } else {
        ("Delete all of these sessions?", "Delete all")
    };
    heading(ui, Icon::Trash, color::red(), question);
    ui.add_space(8.0);
    meaning(ui, &what(name, sessions, at_work, pinned_stay));
    answers(ui, |ui, size| {
        Button::danger(answer).size(size).show(ui).clicked()
    })
}

fn what(name: &str, sessions: usize, at_work: usize, pinned_stay: bool) -> String {
    let mut text = match sessions {
        1 => format!("The session in “{name}” and its whole conversation"),
        n => format!("The {n} sessions in “{name}” and their whole conversations"),
    };
    text += " will be gone for good. The files in your project stay as they are.";
    text += &stopped(at_work);
    if pinned_stay {
        text += " The pinned ones stay.";
    }
    text
}

pub(super) fn stopped(at_work: usize) -> String {
    match at_work {
        0 => String::new(),
        1 => " One of them is still at work and will be stopped.".into(),
        n => format!(" {n} of them are still at work and will be stopped."),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_says_what_goes_and_what_stays() {
        let one = what("lab/", 1, 0, false);
        assert!(one.starts_with("The session in “lab/” and its") && one.ends_with("they are."));
        let more = what("lab/", 3, 1, true);
        assert!(more.starts_with("The 3 sessions in “lab/”"));
        assert!(more.contains("One of them is still at work") && more.ends_with("ones stay."));
    }
}
