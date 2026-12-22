use eframe::egui::{Color32, Popup, RectAlign, Ui};

use common::PermissionMode;

use crate::state::Action;
use crate::ui::icons::Icon;
use crate::ui::theme::color;
use crate::ui::widgets::{self, MenuRow};
use crate::views::ViewContext;

pub(super) fn mode_picker(
    ui: &mut Ui,
    cx: &mut ViewContext<'_>,
    place: RectAlign,
    with_text: bool,
) {
    let current = cx.state.composer.mode;
    let id = ui.make_persistent_id("mode-menu");
    let open = Popup::is_id_open(ui.ctx(), id);
    let text = if with_text { current.label() } else { "" };
    let label = format!("Permission mode: {} (Shift Tab)", current.label());
    let button = widgets::picker(ui, Some(look(current)), text, &label, open);
    widgets::dropdown(&button, id, place, 320.0, |ui| {
        widgets::menu_label(ui, "what the agent may do");
        for mode in PermissionMode::ALL {
            let (icon, tint) = look(mode);
            let (title, detail) = describe(mode);
            let row = MenuRow::new(title)
                .icon(icon, tint)
                .detail(detail)
                .selected(mode == current)
                .show(ui);
            if row.clicked() {
                cx.act(Action::SetMode(mode));
                ui.close();
            }
        }
    });
}

fn look(mode: PermissionMode) -> (Icon, Color32) {
    match mode {
        PermissionMode::AskBeforeEdits => (Icon::Shield, color::secondary()),
        PermissionMode::AutoAcceptEdits => (Icon::Pencil, color::accent_text()),
        PermissionMode::Plan => (Icon::List, color::blue()),
    }
}

fn describe(mode: PermissionMode) -> (&'static str, &'static str) {
    match mode {
        PermissionMode::AskBeforeEdits => ("Ask before edits", "You approve every change first"),
        PermissionMode::AutoAcceptEdits => ("Auto-accept edits", "Changes files without asking"),
        PermissionMode::Plan => ("Plan mode", "Shows you a plan before it changes anything"),
    }
}
