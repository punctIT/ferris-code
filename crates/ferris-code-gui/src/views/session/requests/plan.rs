use eframe::egui::{Label, RichText, Ui};

use common::AskReply;
use common::client::words::plan::{NOTE, OPTIONS, OWN_WORDS, TITLE, reply};

use crate::ui::icons::Icon;
use crate::ui::theme::{self, color};
use crate::views::ViewContext;
use crate::views::session::requests::choices::{Picked, choices};
use crate::views::session::requests::{heading, listens};

pub(super) fn ask(ui: &mut Ui, cx: &mut ViewContext<'_>) -> Option<AskReply> {
    heading(ui, Icon::List, color::blue(), TITLE);
    ui.add_space(10.0);
    let note = RichText::new(NOTE)
        .font(theme::sans(13.5))
        .color(color::secondary());
    ui.add(Label::new(note).wrap());
    ui.add_space(14.0);
    let listens = listens(ui, cx);
    let picked = choices(ui, &mut cx.state.reply, &OPTIONS, OWN_WORDS, listens)?;
    Some(match picked {
        Picked::Option(option) => reply(option),
        Picked::Words(why) => AskReply::Deny { why: Some(why) },
    })
}
