use eframe::egui::{Id, Popup, Response, Ui};

use common::FolderAccess;

use crate::state::{Action, Dialog};
use crate::ui::icons::Icon;
use crate::ui::surfaces::glass;
use crate::ui::theme::color;
use crate::ui::widgets::{self, MenuRow};
use crate::views::ViewContext;
use crate::views::workspaces::card::Card;

const WIDTH: f32 = 224.0;

pub(super) fn on_click(button: &Response, id: Id, cx: &mut ViewContext<'_>, card: &Card<'_>) {
    show(Popup::menu(button).id(id), cx, card);
}

pub(super) fn on_right_click(head: &Response, cx: &mut ViewContext<'_>, card: &Card<'_>) {
    show(Popup::context_menu(head), cx, card);
}

fn show(popup: Popup<'_>, cx: &mut ViewContext<'_>, card: &Card<'_>) {
    popup.frame(glass::menu()).width(WIDTH).show(|ui| {
        ui.spacing_mut().item_spacing.y = 1.0;
        choices(ui, cx, card);
    });
}

fn choices(ui: &mut Ui, cx: &mut ViewContext<'_>, card: &Card<'_>) {
    let info = card.info;
    let folder = || info.folder.clone();
    let mut item = |ui: &mut Ui, icon, text, action: &dyn Fn() -> Action| {
        let row = MenuRow::new(text).icon(icon, color::secondary());
        if row.show(ui).clicked() {
            cx.act(action());
        }
    };
    if info.access != FolderAccess::Missing {
        item(ui, Icon::Plus, "New session here", &|| card.start());
        item(ui, Icon::Folder, "Show in folder", &|| {
            Action::ShowFolder(folder())
        });
    }
    item(ui, Icon::Copy, "Copy path", &|| Action::Copy(folder()));
    match info.access {
        FolderAccess::Untrusted => item(ui, Icon::Shield, "Trust this folder…", &|| {
            Action::Ask(Dialog::Trust(card.workspace()))
        }),
        FolderAccess::Trusted if info.is_listed => {
            item(ui, Icon::Shield, "Stop trusting it", &|| {
                Action::DistrustFolder(folder())
            });
        }
        _ => {}
    }
    widgets::menu_divider(ui);
    let remove = MenuRow::new("Remove…").icon(Icon::Trash, color::red());
    if remove.show(ui).clicked() {
        cx.act(card.remove());
    }
}
