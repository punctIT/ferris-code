use eframe::egui::Ui;

use common::{AskReply, Question};

use crate::ui::icons::Icon;
use crate::ui::theme::color;
use crate::views::ViewContext;
use crate::views::session::requests::choices::{Picked, choices};
use crate::views::session::requests::{heading, listens};

pub(super) fn ask(ui: &mut Ui, cx: &mut ViewContext<'_>, question: &Question) -> Option<AskReply> {
    heading(ui, Icon::Chat, color::accent_text(), &question.text);
    ui.add_space(14.0);
    let options: Vec<&str> = question.options.iter().map(String::as_str).collect();
    let own_words = if options.is_empty() {
        "Write your answer"
    } else {
        "Write another answer"
    };
    let listens = listens(ui, cx);
    let picked = choices(ui, &mut cx.state.reply, &options, own_words, listens)?;
    Some(AskReply::Answer(match picked {
        Picked::Option(index) => question.options.get(index)?.clone(),
        Picked::Words(words) => words,
    }))
}
