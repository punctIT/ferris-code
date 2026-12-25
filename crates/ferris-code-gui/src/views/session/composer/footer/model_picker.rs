use eframe::egui::style::ScrollAnimation;
use eframe::egui::{Align, Popup, RectAlign, Ui};

use common::{AgentModels, AllowedModels, SessionKind};

use crate::state::{Action, SettingsPage};
use crate::ui::widgets::{self, MenuRow};
use crate::views::ViewContext;
use crate::views::shared::menus::model_search::ModelSearch;

const NO_MODEL: &str = "No model";
const ONLY_CHATS: &str = "only chats";
const DRAWS: &str = "makes pictures";

pub(super) fn width(ui: &Ui, cx: &ViewContext<'_>) -> f32 {
    let model = cx.store.model(&cx.choice().model);
    widgets::picker_width(ui, false, model.map_or(NO_MODEL, |m| &m.short))
}

pub(super) fn model_picker(
    ui: &mut Ui,
    cx: &mut ViewContext<'_>,
    place: RectAlign,
    max_width: f32,
) {
    let model = cx.store.model(&cx.choice().model);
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
    let search = ModelSearch::show(ui, "composer", cx.store.models.len());
    widgets::menu_list(ui, |ui| models(ui, cx, &search));
    let empty = cx.store.models.is_empty();
    if empty {
        widgets::menu_label(ui, "no models yet");
    } else {
        widgets::menu_divider(ui);
        let open = cx.store.agent_models != AllowedModels::SameModel;
        let own = open && cx.state.composer.agents != AgentModels::default();
        let note = if own { "own model" } else { "same model" };
        if widgets::menu_item(ui, "Agents", Some(note)).clicked() {
            cx.act(Action::OpenSettings(Some(SettingsPage::Agents)));
            ui.close();
        }
    }
    let model = cx.store.model(&cx.choice().model);
    let provider = model.and_then(|model| cx.store.provider(model.provider));
    if let Some(info) = provider.filter(|info| info.plan.is_some())
        && let Some(page) = &info.usage_page
    {
        let using = format!("Using {} plan", info.name);
        if widgets::menu_item(ui, &using, Some("manage usage")).clicked() {
            cx.act(Action::OpenOutside(page.clone()));
            ui.close();
        }
    }
    let label = if empty {
        "Add a provider"
    } else {
        "Manage providers"
    };
    if widgets::menu_item(ui, label, None).clicked() {
        cx.act(Action::OpenSettings(Some(SettingsPage::Providers)));
        ui.close();
    }
}

fn models(ui: &mut Ui, cx: &mut ViewContext<'_>, search: &ModelSearch) {
    let store = cx.store;
    let chosen = cx.choice().model;
    let mut entered = search.entered;
    let mut found = store.models.is_empty();
    for provider in &store.providers {
        let shown = provider.is_ready();
        let mut models = store
            .models
            .iter()
            .filter(|m| m.provider == provider.kind && shown && search.finds(m))
            .peekable();
        if models.peek().is_none() {
            continue;
        }
        found = true;
        widgets::menu_label(ui, &provider.label);
        for m in models {
            let fits = m.uses_tools || cx.state.kind == SessionKind::Chat;
            let usable = m.available && fits;
            let selected = m.id == chosen;
            let mut row = MenuRow::new(&m.name).selected(selected).enabled(usable);
            let about = match (fits, m.draws) {
                (false, _) => Some(ONLY_CHATS),
                (true, true) => Some(DRAWS),
                (true, false) => None,
            };
            if let Some(note) = m.note.as_deref().or(about) {
                row = row.note(note);
            }
            let row = row.show(ui);
            if selected && search.just_opened {
                row.scroll_to_me_animation(Some(Align::Center), ScrollAnimation::none());
            }
            if row.clicked() || (usable && std::mem::take(&mut entered)) {
                cx.actions.push(Action::SelectModel(m.id.clone()));
                ui.close();
            }
        }
    }
    if !found {
        widgets::menu_label(ui, "no such model");
    }
}
