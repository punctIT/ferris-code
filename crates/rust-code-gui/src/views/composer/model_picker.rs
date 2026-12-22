use eframe::egui::{Popup, RectAlign, Ui};

use common::ProviderKind;

use crate::state::{Action, SettingsPage};
use crate::ui::widgets::{self, MenuRow};
use crate::views::ViewContext;

pub(super) fn model_picker(ui: &mut Ui, cx: &mut ViewContext<'_>, place: RectAlign) {
    let current = cx
        .store
        .model(&cx.state.composer.model)
        .map_or_else(|| cx.state.composer.model.clone(), |m| m.short.clone());
    let id = ui.make_persistent_id("model-menu");
    let open = Popup::is_id_open(ui.ctx(), id);
    let button = widgets::picker(ui, None, &current, "Choose a model", open);
    widgets::dropdown(&button, id, place, 272.0, |ui| model_menu(ui, cx));
}

fn model_menu(ui: &mut Ui, cx: &mut ViewContext<'_>) {
    for provider in ProviderKind::ALL {
        let shown = cx
            .store
            .provider(provider)
            .is_none_or(|p| p.enabled && (p.key_hint.is_some() || !provider.needs_key()));
        let mut models = cx
            .store
            .models
            .iter()
            .filter(|m| m.provider == provider && shown)
            .peekable();
        if models.peek().is_none() {
            continue;
        }
        widgets::menu_label(ui, provider.label());
        for m in models {
            let mut row = MenuRow::new(&m.name)
                .selected(m.id == cx.state.composer.model)
                .enabled(m.available);
            if let Some(note) = &m.note {
                row = row.note(note);
            }
            if row.show(ui).clicked() {
                cx.actions.push(Action::SelectModel(m.id.clone()));
                ui.close();
            }
        }
    }
    widgets::menu_divider(ui);
    if widgets::menu_item(ui, "Manage providers", None).clicked() {
        cx.act(Action::OpenSettings(Some(SettingsPage::Providers)));
        ui.close();
    }
}
