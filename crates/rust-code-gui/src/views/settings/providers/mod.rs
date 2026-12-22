mod detail;
mod list;

use eframe::egui::{Label, Painter, Rect, RichText, Stroke, Ui};

use common::{ModelInfo, ProviderInfo, ProviderKind, ProviderStatus, ProviderUpdate};

use crate::state::Action;
use crate::ui::theme::{self, color};
use crate::views::ViewContext;
use crate::views::settings::providers::detail::detail;
use crate::views::settings::providers::list::list;

pub fn show(ui: &mut Ui, cx: &mut ViewContext<'_>) {
    match cx.state.settings.editing {
        Some(kind) => {
            if let Some(info) = cx.store.provider(kind) {
                detail(ui, cx, info);
            }
        }
        None => list(ui, cx),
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

pub(in crate::views::settings) fn hairline(p: &Painter, row: Rect) {
    p.hline(
        row.x_range(),
        row.bottom(),
        Stroke::new(1.0, color::border()),
    );
}

pub(in crate::views::settings) fn note(ui: &mut Ui, text: &str) {
    ui.add(
        Label::new(
            RichText::new(text)
                .font(theme::sans(12.5))
                .color(color::muted()),
        )
        .wrap(),
    );
}
