use eframe::egui::{CentralPanel, Frame, Id, Margin, Panel, Ui};

use common::SessionId;

use crate::state::Action;
use crate::state::store::OpenSession;
use crate::ui::icons::Icon;
use crate::views::ViewContext;
use crate::views::session::{conversation, requests};
use crate::views::side_panels::preview::talks::input::Input;
use crate::views::side_panels::preview::top::header::{Buttons, header};

pub(in crate::views::side_panels::preview) fn aside(
    ui: &mut Ui,
    cx: &mut ViewContext<'_>,
    open: &OpenSession,
    id: SessionId,
) {
    let store = cx.store;
    let talk = store.agent.as_ref().filter(|talk| talk.summary.id == id);
    heading(ui, cx, id);
    Panel::bottom(Id::unique(("aside-words", id.0)))
        .show_separator_line(false)
        .frame(Frame::new().inner_margin(Margin::same(12)))
        .show(ui, |ui| {
            let ask = talk.and_then(|talk| talk.asks.first());
            match ask.filter(|_| open.asks.is_empty()) {
                Some(ask) => requests::show(ui, cx, id, ask),
                None => input(id, talk).show(ui, cx),
            }
        });
    CentralPanel::no_frame().show(ui, |ui| match talk {
        Some(talk) if talk.messages.is_empty() => {}
        Some(talk) => conversation::thread(ui, cx, talk),
        None => conversation::loading(ui, cx),
    });
}

fn heading(ui: &mut Ui, cx: &mut ViewContext<'_>, id: SessionId) {
    let (mut delete, mut new) = (false, false);
    header(ui, None, "side chat", |ui, rect| {
        let mut buttons = Buttons::of(rect);
        delete = buttons.button(ui, Icon::Trash, "Delete this side chat");
        new = buttons.button(ui, Icon::Plus, "New side chat");
        buttons.right
    });
    if delete {
        cx.act(Action::AskToDelete(id));
    } else if new {
        cx.act(Action::NewAside);
    }
}

fn input(id: SessionId, talk: Option<&OpenSession>) -> Input {
    let asks = talk.is_some_and(|talk| !talk.asks.is_empty());
    Input {
        to: id,
        label: "Side question",
        hint: match asks {
            true => "Answer the main question first…",
            false => "Ask something on the side…",
        },
        sends: Action::SendInSide(id),
        can_stop: talk.is_some_and(OpenSession::is_busy),
        is_shown: talk.is_some(),
        takes_focus: talk.is_some_and(|talk| talk.messages.is_empty()),
    }
}
