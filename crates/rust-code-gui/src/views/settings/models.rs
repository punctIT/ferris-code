use common::SubagentKind;
use eframe::egui::{Popup, Ui};

use crate::state::Action;
use crate::ui::widgets;
use crate::views::ViewContext;
use crate::views::settings::controls::select_button;

const MENU: f32 = 260.0;

pub(super) fn default_model(ui: &mut Ui, cx: &mut ViewContext<'_>) {
    let model = cx.store.model(&cx.state.composer.model);
    let Some(current) = model.map(|m| m.name.clone()) else {
        ui.add_enabled_ui(false, |ui| select_button(ui, "Service unavailable", 230.0));
        return;
    };
    let resp = select_button(ui, &current, 230.0);
    Popup::menu(&resp)
        .frame(widgets::popup_frame())
        .width(MENU)
        .show(|ui| {
            if let Some(model) = available(ui, cx) {
                cx.act(Action::SelectModel(model));
                ui.close();
            }
        });
}

pub(super) fn agent_model(
    ui: &mut Ui,
    cx: &mut ViewContext<'_>,
    kind: &SubagentKind,
    usual: &str,
    width: f32,
) {
    let chosen = cx.state.composer.agents.of(kind);
    let current = match chosen {
        None => usual.to_owned(),
        Some(id) => match cx.store.model(id) {
            Some(model) if model.available => model.name.clone(),
            Some(model) => format!("{} (not available)", model.name),
            None => "No longer available".to_owned(),
        },
    };
    let button = select_button(ui, &current, width);
    Popup::menu(&button)
        .frame(widgets::popup_frame())
        .width(MENU)
        .show(|ui| {
            let back = widgets::menu_item(ui, usual, None).clicked();
            widgets::menu_divider(ui);
            let model = available(ui, cx);
            if back || model.is_some() {
                let kind = kind.clone();
                cx.act(Action::SetAgentModel { kind, model });
                ui.close();
            }
        });
}

fn available(ui: &mut Ui, cx: &ViewContext<'_>) -> Option<String> {
    let mut picked = None;
    widgets::menu_list(ui, |ui| {
        for model in cx.store.models.iter().filter(|model| model.available) {
            let provider = cx.store.provider(model.provider);
            let provider = provider.map(|provider| provider.label.as_str());
            if widgets::menu_item(ui, &model.name, provider).clicked() {
                picked = Some(model.id.clone());
            }
        }
    });
    picked
}
