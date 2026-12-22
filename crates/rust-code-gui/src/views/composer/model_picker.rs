use eframe::egui::style::ScrollAnimation;
use eframe::egui::{Align, Id, Popup, RectAlign, Ui};

use common::AgentModels;

use crate::state::{Action, SettingsPage};
use crate::ui::widgets::{self, MenuRow};
use crate::views::ViewContext;

const NO_MODEL: &str = "No model";

pub(super) fn width(ui: &Ui, cx: &ViewContext<'_>) -> f32 {
    let model = cx.store.model(&cx.state.composer.model);
    widgets::picker_width(ui, false, model.map_or(NO_MODEL, |m| &m.short))
}

pub(super) fn model_picker(
    ui: &mut Ui,
    cx: &mut ViewContext<'_>,
    place: RectAlign,
    max_width: f32,
) {
    let model = cx.store.model(&cx.state.composer.model);
    let current = model.map_or(NO_MODEL, |m| &m.short);
    let label = model.map_or_else(
        || "Choose a model".to_owned(),
        |m| format!("Model: {}", m.name),
    );
    let id = ui.make_persistent_id("model-menu");
    let open = Popup::is_id_open(ui.ctx(), id);
    let button = widgets::picker(ui, None, current, &label, open, max_width);
    widgets::dropdown(&button, id, place, 272.0, |ui| model_menu(ui, cx));
}

fn model_menu(ui: &mut Ui, cx: &mut ViewContext<'_>) {
    widgets::menu_list(ui, |ui| models(ui, cx));
    let empty = cx.store.models.is_empty();
    if empty {
        widgets::menu_label(ui, "no models yet");
    } else {
        widgets::menu_divider(ui);
        let own = cx.state.composer.agents != AgentModels::default();
        let note = if own { "own model" } else { "same model" };
        if widgets::menu_item(ui, "Agents", Some(note)).clicked() {
            cx.act(Action::OpenSettings(Some(SettingsPage::Agents)));
            ui.close();
        }
    }
    let label = if empty {
        "Add an API key"
    } else {
        "Manage providers"
    };
    if widgets::menu_item(ui, label, None).clicked() {
        cx.act(Action::OpenSettings(Some(SettingsPage::Providers)));
        ui.close();
    }
}

fn models(ui: &mut Ui, cx: &mut ViewContext<'_>) {
    let store = cx.store;
    let opened = just_opened(ui);
    for provider in &store.providers {
        let shown = provider.enabled && (provider.key_hint.is_some() || !provider.needs_key);
        let mut models = store
            .models
            .iter()
            .filter(|m| m.provider == provider.kind && shown)
            .peekable();
        if models.peek().is_none() {
            continue;
        }
        widgets::menu_label(ui, &provider.label);
        for m in models {
            let selected = m.id == cx.state.composer.model;
            let mut row = MenuRow::new(&m.name)
                .selected(selected)
                .enabled(m.available);
            if let Some(note) = &m.note {
                row = row.note(note);
            }
            let row = row.show(ui);
            if selected && opened {
                row.scroll_to_me_animation(Some(Align::Center), ScrollAnimation::none());
            }
            if row.clicked() {
                cx.actions.push(Action::SelectModel(m.id.clone()));
                ui.close();
            }
        }
    }
}

fn just_opened(ui: &Ui) -> bool {
    const FEW: u64 = 3;
    let now = ui.ctx().cumulative_pass_nr();
    let id = Id::unique("model-menu-opened");
    ui.data_mut(|data| {
        let (since, last) = data.get_temp::<(u64, u64)>(id).unwrap_or_default();
        let since = if last + 1 < now { now } else { since };
        data.insert_temp(id, (since, now));
        now < since + FEW
    })
}
