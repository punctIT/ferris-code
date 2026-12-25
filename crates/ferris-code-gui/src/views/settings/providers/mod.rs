mod detail;
mod list;
pub(super) mod models;
mod own;
mod plans;

use eframe::egui::Ui;

use common::{ModelInfo, ProviderInfo, ProviderKind, ProviderStatus, ProviderUpdate};

use crate::state::store::Store;
use crate::state::{Action, ProvidersTab, SettingsState};
use crate::ui::widgets;
use crate::views::ViewContext;
use crate::views::settings::providers::detail::detail;
use crate::views::settings::providers::list::list;
use crate::views::settings::providers::plans::plans;

pub fn show(ui: &mut Ui, cx: &mut ViewContext<'_>) {
    if let Some(form) = cx.state.settings.own.take() {
        own::show(ui, cx, form);
        return;
    }
    match cx.state.settings.editing {
        Some(kind) => {
            if let Some(info) = cx.store.provider(kind) {
                detail(ui, cx, info);
            }
        }
        None => {
            tabs(ui, cx);
            match cx.state.settings.tab {
                ProvidersTab::Keys => list(ui, cx),
                ProvidersTab::Plans => plans(ui, cx),
            }
        }
    }
}

fn tabs(ui: &mut Ui, cx: &mut ViewContext<'_>) {
    const TABS: [(ProvidersTab, &str); 2] = [
        (ProvidersTab::Keys, "API keys"),
        (ProvidersTab::Plans, "Subscriptions"),
    ];
    ui.add_space(6.0);
    let tab = &mut cx.state.settings.tab;
    let on = TABS.iter().position(|(known, _)| known == tab);
    let names = TABS.map(|(_, name)| name);
    if let Some(picked) = widgets::choice(ui, "providers-tab", &names, on.unwrap_or(0)) {
        *tab = TABS[picked].0;
    }
    ui.add_space(10.0);
}

pub fn title(settings: &SettingsState, store: &Store) -> Option<String> {
    let editing = settings.editing.map(|kind| store.provider(kind));
    match editing {
        Some(info) => Some(info.map_or_else(String::new, |info| info.name.clone())),
        None => settings.own.as_ref().map(|_| "Add a provider".to_owned()),
    }
}

pub(super) fn models_of<'a>(
    cx: &ViewContext<'a>,
    kind: ProviderKind,
) -> impl Iterator<Item = &'a ModelInfo> {
    let store = cx.store;
    store.models.iter().filter(move |m| m.provider == kind)
}

pub(super) fn is_set_up(info: &ProviderInfo) -> bool {
    if info.own.is_some() {
        return true;
    }
    if info.plan.is_some() {
        return info.has_access();
    }
    if info.needs_key {
        return info.key_hint.is_some();
    }
    let answers = matches!(
        info.status,
        ProviderStatus::Connected { .. } | ProviderStatus::Checking
    );
    answers || info.base_url != info.default_url || info.key_hint.is_some()
}

pub(super) fn set_enabled(cx: &mut ViewContext<'_>, info: &ProviderInfo, enabled: bool) {
    cx.act(Action::UpdateProvider(ProviderUpdate {
        kind: info.kind,
        enabled,
        api_key: None,
        base_url: info.base_url.clone(),
    }));
}
