use eframe::egui::Ui;

use common::{SearchEngine, SearchUpdate};

use crate::state::Action;
use crate::ui::widgets;
use crate::views::ViewContext;
use crate::views::settings::controls::keys::{key_field, key_link, saved_key};
use crate::views::settings::controls::{note, section, setting};

pub(in crate::views::settings) fn show(ui: &mut Ui, cx: &mut ViewContext<'_>) {
    let Some(search) = &cx.store.search else {
        return;
    };
    let update = |on, engine, api_key| {
        Action::UpdateSearch(SearchUpdate {
            on,
            engine,
            api_key,
        })
    };
    let label = "Let the agent search the web";
    setting(
        ui,
        label,
        "It asks you first. What it searches for is sent to the search engine below.",
        60.0,
        |ui| {
            if widgets::toggle(ui, search.on, label).clicked() {
                cx.act(update(!search.on, search.engine, None));
            }
        },
    );
    if !search.on {
        return;
    }
    let Some(chosen) = search.engines.iter().find(|e| e.engine == search.engine) else {
        return;
    };
    setting(ui, "Search engine", &chosen.about, 260.0, |ui| {
        let names: Vec<&str> = SearchEngine::ALL.iter().map(|e| e.name()).collect();
        let selected = SearchEngine::ALL.iter().position(|e| *e == search.engine);
        if let Some(i) = widgets::choice(ui, "engine", &names, selected.unwrap_or(0)) {
            cx.act(update(true, SearchEngine::ALL[i], None));
        }
    });

    section(ui, "api key");
    let hint = match &chosen.key_hint {
        Some(_) => "Paste a new key to replace the saved one",
        None if search.engine.needs_key() => "Paste your API key",
        None => "Only if you have one",
    };
    let enter = key_field(ui, &mut cx.state.settings, hint);
    match &chosen.key_hint {
        Some(saved) => {
            if saved_key(ui, saved) {
                cx.act(Action::ForgetSearchKey(search.engine));
            }
        }
        None => key_link(ui, &chosen.key_page),
    }
    if search.engine.needs_key() && chosen.key_hint.is_none() {
        note(ui, "The agent can't search until you add a key.");
    }
    ui.add_space(12.0);
    let key = cx.state.settings.key.trim().to_owned();
    let can_save = !key.is_empty();
    let save = widgets::Button::strong("Save").enabled(can_save).show(ui);
    if save.clicked() || (enter && can_save) {
        cx.act(update(true, search.engine, Some(key)));
        cx.state.settings.key.clear();
        cx.state.settings.show_key = false;
    }
}
