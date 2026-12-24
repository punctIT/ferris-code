mod detail;
mod list;
pub(super) mod models;
mod own;

use eframe::egui::Ui;

use common::{ModelInfo, ProviderInfo, ProviderKind, ProviderStatus, ProviderUpdate};

use crate::state::store::Store;
use crate::state::{Action, SettingsState};
use crate::views::ViewContext;
use crate::views::settings::providers::detail::detail;
use crate::views::settings::providers::list::list;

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
        None => list(ui, cx),
    }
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
