use eframe::egui::{EmbeddedView, Id, Ui};

use common::SessionId;

use crate::platform::web::Trouble;
use crate::state::side_panels::studio::Board;
use crate::state::store::{OpenSession, Store};
use crate::state::{Action, PreviewKind};
use crate::ui::icons::Icon;
use crate::ui::theme::color;
use crate::views::ViewContext;
use crate::views::side_panels::preview::note;
use crate::views::side_panels::preview::site::{AROUND, ROUNDING};
use crate::views::side_panels::preview::top::header::{Buttons, header};

pub fn view_id() -> Id {
    Id::unique("design-page")
}

pub(super) fn studio(ui: &mut Ui, cx: &mut ViewContext<'_>, open: &OpenSession) {
    let session = open.summary.id;
    let Some(board) = cx.state.preview.boards.get_mut(&session) else {
        return;
    };
    let question = board.question.take().map(Action::Write);
    let asked = top(ui, board, (cx.store, session)).or(question);
    if let Some(trouble) = board.trouble {
        let text = match trouble {
            Trouble::NoEngine => "Web pages can't be shown here.",
            Trouble::Stopped => "The page stopped working.",
        };
        note(ui, text);
    } else if board.is_empty() {
        note(ui, "None");
    } else {
        let area = ui.available_rect_before_wrap().shrink(AROUND);
        if area.is_positive() {
            ui.painter().rect_filled(area, ROUNDING, color::bg());
            EmbeddedView::new(view_id()).above().show_in(ui, area);
        }
    }
    if let Some(action) = asked {
        cx.act(action);
    }
}

fn top(ui: &mut Ui, board: &mut Board, (store, session): (&Store, SessionId)) -> Option<Action> {
    let mut asked = None;
    let focused = board.focused();
    let steps = focused.map(|(_, design)| design.can_go());
    let path = focused.map(|(path, _)| path.to_owned());
    let title = path.as_deref().unwrap_or("All pages");
    header(ui, Some(Icon::Palette), title, |ui, rect| {
        let mut place = Buttons::of(rect);
        let Some(path) = &path else {
            return place.right;
        };
        if let Some(Ok(file)) = store.file(session, path)
            && place.button(ui, Icon::Outside, "Open in its own program")
        {
            asked = Some(Action::OpenInProgram(file.place.clone()));
        }
        if place.button(ui, Icon::Code, "Show as it is written") {
            asked = Some(Action::OpenPreview(PreviewKind::File(path.clone())));
        }
        let (back, forward) = steps.unwrap_or_default();
        let now = ui.input(|input| input.time);
        if forward && place.button(ui, Icon::Redo, "Do it again") {
            board.take_back(now, false);
        }
        if back && place.button(ui, Icon::Undo, "Undo your last change") {
            board.take_back(now, true);
        }
        place.right
    });
    asked
}
