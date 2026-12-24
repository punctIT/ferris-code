use common::{ModelInfo, SubagentKind};
use eframe::egui::{Popup, PopupCloseBehavior, Ui};

use crate::state::Action;
use crate::ui::surfaces::glass;
use crate::ui::widgets;
use crate::views::ViewContext;
use crate::views::settings::controls::select_button;
use crate::views::shared::model_search::ModelSearch;

const MENU: f32 = 260.0;

pub(in crate::views::settings) fn default_model(ui: &mut Ui, cx: &mut ViewContext<'_>) {
    let model = cx.store.model(cx.state.usual_model(cx.store));
    let Some(current) = model.map(|m| m.name.clone()) else {
        ui.add_enabled_ui(false, |ui| select_button(ui, "Service unavailable", 230.0));
        return;
    };
    let resp = select_button(ui, &current, 230.0);
    Popup::menu(&resp)
        .close_behavior(PopupCloseBehavior::CloseOnClickOutside)
        .frame(glass::menu())
        .width(MENU)
        .show(|ui| {
            if let Some(model) = available(ui, cx, |model| !model.draws) {
                cx.act(Action::SetUsualModel(model));
                ui.close();
            }
        });
}

pub(in crate::views::settings) fn agent_model(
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
        .close_behavior(PopupCloseBehavior::CloseOnClickOutside)
        .frame(glass::menu())
        .width(MENU)
        .show(|ui| {
            let back = widgets::menu_item(ui, usual, None).clicked();
            widgets::menu_divider(ui);
            let model = available(ui, cx, |model| model.uses_tools);
            if back || model.is_some() {
                let kind = kind.clone();
                cx.act(Action::SetAgentModel { kind, model });
                ui.close();
            }
        });
}

fn available(ui: &mut Ui, cx: &ViewContext<'_>, fits: fn(&ModelInfo) -> bool) -> Option<String> {
    let models = || {
        let models = cx.store.models.iter();
        models.filter(|model| model.available && fits(model))
    };
    let search = ModelSearch::show(ui, "settings", models().count());
    let mut entered = search.entered;
    let mut picked = None;
    widgets::menu_list(ui, |ui| {
        for model in models().filter(|model| search.finds(model)) {
            let provider = cx.store.provider(model.provider);
            let provider = provider.map(|provider| provider.label.as_str());
            let row = widgets::menu_item(ui, &model.name, provider);
            if row.clicked() || std::mem::take(&mut entered) {
                picked = Some(model.id.clone());
            }
        }
    });
    picked
}
