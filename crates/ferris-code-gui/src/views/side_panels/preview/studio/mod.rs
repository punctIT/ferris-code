mod controls;
mod inspector;

use eframe::egui::{EmbeddedView, Id, Rect, Ui, UiBuilder, pos2};

use common::SessionId;

use crate::platform::web::Trouble;
use crate::state::side_panels::studio::Board;
use crate::state::side_panels::studio::stage::Tool;
use crate::state::store::{OpenSession, Store};
use crate::state::{Action, PreviewKind};
use crate::ui::icons::Icon;
use crate::ui::theme::color;
use crate::views::ViewContext;
use crate::views::side_panels::preview::note;
use crate::views::side_panels::preview::site::{AROUND, ROUNDING};
use crate::views::side_panels::preview::studio::controls::{BAR, controls};
use crate::views::side_panels::preview::studio::inspector::inspector;
use crate::views::side_panels::preview::top::header::{Buttons, header};

const LOWEST: f32 = 120.0;

pub fn view_id() -> Id {
    Id::unique("design-page")
}

pub(super) fn studio(ui: &mut Ui, cx: &mut ViewContext<'_>, open: &OpenSession) {
    let session = open.summary.id;
    let Some(board) = cx.state.preview.boards.get_mut(&session) else {
        return;
    };
    let mut asked = None;
    top(ui, board, (cx.store, session), &mut asked);
    if let Some(trouble) = board.trouble {
        let text = match trouble {
            Trouble::NoEngine => "Web pages can't be shown here.",
            Trouble::Stopped => "The page stopped working.",
        };
        note(ui, text);
    } else if board.is_empty() {
        note(ui, "None");
    } else {
        whiteboard(ui, board, &mut asked);
    }
    if let Some(action) = asked {
        cx.act(action);
    }
}

fn top(
    ui: &mut Ui,
    board: &mut Board,
    (store, session): (&Store, SessionId),
    asked: &mut Option<Action>,
) {
    let path = board.focused().map(|(path, _)| path.to_owned());
    let title = path.as_deref().unwrap_or("All pages");
    header(ui, Some(Icon::Palette), title, |ui, rect| {
        let mut place = Buttons::of(rect);
        if let Some(path) = &path {
            if let Some(Ok(file)) = store.file(session, path)
                && place.button(ui, Icon::Outside, "Open in its own program")
            {
                *asked = Some(Action::OpenInProgram(file.place.clone()));
            }
            if place.button(ui, Icon::Code, "Show as it is written") {
                *asked = Some(Action::OpenPreview(PreviewKind::File(path.clone())));
            }
        }
        if board.is_empty() {
            return place.right;
        }
        for (icon, label, tool) in [
            (Icon::Play, "Try it", Tool::Try),
            (Icon::Pencil, "Change it by hand", Tool::Change),
        ] {
            let is_on = board.tool() == tool;
            if place.lit(ui, icon, label, is_on) {
                board.hold(if is_on { Tool::Look } else { tool });
            }
        }
        let can_undo = board.focused().is_some_and(|(_, design)| design.can_undo());
        if can_undo && place.button(ui, Icon::Undo, "Undo your last change") {
            board.undo(ui.input(|input| input.time));
        }
        place.right
    });
}

fn whiteboard(ui: &mut Ui, board: &mut Board, asked: &mut Option<Action>) {
    let room = ui.available_rect_before_wrap();
    let bar = Rect::from_min_max(pos2(room.left(), room.bottom() - BAR), room.max);
    let mut below = bar.top();
    if let Some((path, design)) = board.focused_mut()
        && design.chosen.is_some()
    {
        let memory = Id::unique("inspector-height");
        let known = ui
            .data(|data| data.get_temp::<f32>(memory))
            .unwrap_or(150.0);
        let height = known.min((bar.top() - room.top() - LOWEST).max(0.0));
        below -= height;
        let area = Rect::from_min_max(pos2(room.left(), below), pos2(room.right(), bar.top()));
        let mut inside = ui.new_child(UiBuilder::new().id_salt("inspector").max_rect(area));
        inside.set_clip_rect(area.intersect(ui.clip_rect()));
        let needed = inspector(&mut inside, design, path, asked);
        if (needed - known).abs() > 0.5 {
            ui.data_mut(|data| data.insert_temp(memory, needed));
            ui.ctx().request_repaint();
        }
    }
    let area = Rect::from_min_max(room.min, pos2(room.right(), below)).shrink(AROUND);
    if area.is_positive() {
        ui.painter().rect_filled(area, ROUNDING, color::bg());
        EmbeddedView::new(view_id()).above().show_in(ui, area);
    }
    controls(ui, board, bar);
}
