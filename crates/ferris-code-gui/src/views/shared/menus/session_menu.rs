use eframe::egui::{Id, Popup, Response, Ui};

use common::{SessionKind, SessionSummary};

use crate::state::Action;
use crate::ui::icons::Icon;
use crate::ui::surfaces::glass;
use crate::ui::theme::color;
use crate::ui::widgets::{self, MenuRow};
use crate::views::ViewContext;

const WIDTH: f32 = 224.0;

pub fn on_click(button: &Response, id: Id, cx: &mut ViewContext<'_>, session: &SessionSummary) {
    show(Popup::menu(button).id(id), cx, session);
}

pub fn on_right_click(row: &Response, cx: &mut ViewContext<'_>, session: &SessionSummary) {
    show(Popup::context_menu(row), cx, session);
}

fn show(popup: Popup<'_>, cx: &mut ViewContext<'_>, session: &SessionSummary) {
    popup.frame(glass::menu()).width(WIDTH).show(|ui| {
        ui.spacing_mut().item_spacing.y = 1.0;
        choices(ui, cx, session);
    });
}

fn choices(ui: &mut Ui, cx: &mut ViewContext<'_>, session: &SessionSummary) {
    let id = session.id;
    let item = |icon, text| MenuRow::new(text).icon(icon, color::secondary());
    if item(Icon::Pencil, "Rename").note("F2").show(ui).clicked() {
        cx.act(Action::AskToRename(id));
    }
    let pin = if session.pinned {
        "Unpin"
    } else {
        "Pin to top"
    };
    if item(Icon::Pin, pin).show(ui).clicked() {
        cx.act(Action::Pin {
            session: id,
            pinned: !session.pinned,
        });
    }
    let folder = session.workspace.as_ref();
    if let Some(workspace) = folder.filter(|_| session.kind == SessionKind::Code) {
        if item(Icon::Folder, "Show in folder").show(ui).clicked() {
            cx.act(Action::ShowFolder(workspace.folder.clone()));
        }
        if item(Icon::Plus, "New session here").show(ui).clicked() {
            cx.act(Action::OpenFolder(workspace.clone()));
            cx.act(Action::NewSession);
        }
    }
    let open = cx.store.open.as_ref().filter(|open| open.summary.id == id);
    if let Some(open) = open.filter(|open| !open.messages.is_empty())
        && item(Icon::Copy, "Copy conversation").show(ui).clicked()
    {
        cx.act(Action::Copy(open.as_markdown()));
    }
    widgets::menu_divider(ui);
    let delete = MenuRow::new("Delete…").icon(Icon::Trash, color::red());
    if delete.show(ui).clicked() {
        cx.act(Action::AskToDelete(id));
    }
}
