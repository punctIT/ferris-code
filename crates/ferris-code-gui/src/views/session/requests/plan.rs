use eframe::egui::{Label, RichText, Ui};

use common::AskReply;

use crate::ui::icons::Icon;
use crate::ui::theme::{self, color};
use crate::views::ViewContext;
use crate::views::session::requests::choices::{Picked, choices};
use crate::views::session::requests::{heading, listens};

const OPTIONS: [&str; 4] = [
    "Yes, and ask me before each edit",
    "Yes, and accept every edit",
    "Yes, and never ask me, not even for commands",
    "No, keep planning",
];

pub(super) fn ask(ui: &mut Ui, cx: &mut ViewContext<'_>) -> Option<AskReply> {
    heading(ui, Icon::List, color::blue(), "Start with this plan?");
    ui.add_space(10.0);
    let note = "Nothing has changed yet.";
    let note = RichText::new(note)
        .font(theme::sans(13.5))
        .color(color::secondary());
    ui.add(Label::new(note).wrap());
    ui.add_space(14.0);
    let listens = listens(ui, cx);
    let own_words = "No, and say what to change";
    let picked = choices(ui, &mut cx.state.reply, &OPTIONS, own_words, listens)?;
    Some(reply(picked))
}

fn reply(picked: Picked) -> AskReply {
    match picked {
        Picked::Option(0) => AskReply::AllowOnce,
        Picked::Option(1) => AskReply::AllowInSession,
        Picked::Option(2) => AskReply::AllowAlways,
        Picked::Option(_) => AskReply::Deny { why: None },
        Picked::Words(why) => AskReply::Deny { why: Some(why) },
    }
}

#[cfg(test)]
mod tests {
    use common::{AskAbout, PermissionMode};

    use super::*;

    #[test]
    fn each_answer_leads_to_the_mode_it_names() {
        let mode = |option| AskAbout::Plan.mode_after(&reply(Picked::Option(option)));
        assert_eq!(mode(0), Some(PermissionMode::AskBeforeEdits));
        assert_eq!(mode(1), Some(PermissionMode::AutoAcceptEdits));
        assert_eq!(mode(2), Some(PermissionMode::FullAuto));
        assert_eq!(mode(3), None);
        let words = reply(Picked::Words("smaller".into()));
        assert_eq!(AskAbout::Plan.mode_after(&words), None);
    }
}
