mod detail;
mod form;
mod list;

use eframe::egui::{
    Align2, Color32, CursorIcon, Id, Label, Painter, Rect, RichText, Role, Sense, Stroke, Ui, Vec2,
    WidgetInfo, pos2, vec2,
};

use common::{ModelInfo, ProviderInfo, ProviderKind, ProviderStatus, ProviderUpdate};

use crate::state::Action;
use crate::ui::icons::{self, Icon};
use crate::ui::theme::{self, color};
use crate::views::ViewContext;
use crate::views::settings::providers::detail::detail;
use crate::views::settings::providers::list::list;

pub fn show(ui: &mut Ui, cx: &mut ViewContext<'_>) {
    match cx.state.settings.editing {
        Some(kind) => {
            let info = info_of(cx, kind);
            detail(ui, cx, &info);
        }
        None => list(ui, cx),
    }
}

pub fn breadcrumb(ui: &mut Ui, head: Rect, kind: ProviderKind) -> bool {
    let font = theme::medium(21.0);
    let cy = head.center().y + 2.0;
    let p = ui.painter().clone();
    let root = p.layout_no_wrap("Providers".to_owned(), font.clone(), Color32::PLACEHOLDER);
    let at = pos2(head.left() + 34.0, cy - root.size().y / 2.0);
    let hit = Rect::from_min_size(at, root.size()).expand2(vec2(6.0, 4.0));
    let back = ui
        .interact(hit, Id::unique("providers-back"), Sense::click())
        .on_hover_cursor(CursorIcon::PointingHand);
    back.widget_info(|| WidgetInfo::labeled(Role::Button, true, "Back to providers"));
    let next = at.x + root.size().x;
    p.galley(
        at,
        root,
        if back.hovered() {
            color::text()
        } else {
            color::muted()
        },
    );
    icons::paint(
        &p,
        Rect::from_center_size(pos2(next + 16.0, cy + 1.0), Vec2::splat(13.0)),
        Icon::ChevronRight,
        color::disabled(),
    );
    p.text(
        pos2(next + 32.0, cy),
        Align2::LEFT_CENTER,
        kind.name(),
        font,
        color::text(),
    );
    back.clicked()
}

pub(super) fn info_of(cx: &ViewContext<'_>, kind: ProviderKind) -> ProviderInfo {
    cx.store
        .provider(kind)
        .cloned()
        .unwrap_or_else(|| ProviderInfo::new(kind))
}

pub(super) fn models_of<'a>(
    cx: &ViewContext<'a>,
    kind: ProviderKind,
) -> impl Iterator<Item = &'a ModelInfo> {
    let store = cx.store;
    store.models.iter().filter(move |m| m.provider == kind)
}

pub(super) fn is_set_up(info: &ProviderInfo) -> bool {
    if info.kind.needs_key() {
        return info.key_hint.is_some();
    }
    matches!(
        info.status,
        ProviderStatus::Connected { .. } | ProviderStatus::Checking
    )
}

pub(super) fn set_enabled(cx: &mut ViewContext<'_>, info: &ProviderInfo, enabled: bool) {
    cx.act(Action::UpdateProvider(ProviderUpdate {
        kind: info.kind,
        enabled,
        api_key: None,
        base_url: info.base_url.clone(),
    }));
}

pub(super) fn hairline(p: &Painter, row: Rect) {
    p.hline(
        row.x_range(),
        row.bottom(),
        Stroke::new(1.0, color::border()),
    );
}

pub(super) fn note(ui: &mut Ui, text: &str) {
    ui.add(
        Label::new(
            RichText::new(text)
                .font(theme::sans(12.5))
                .color(color::muted()),
        )
        .wrap(),
    );
}
