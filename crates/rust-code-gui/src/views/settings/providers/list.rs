use eframe::egui::{
    Align2, Color32, CursorIcon, Id, Rect, Role, Sense, Ui, UiBuilder, Vec2, WidgetInfo, pos2, vec2,
};

use common::{ProviderInfo, ProviderKind, ProviderStatus};

use crate::ui::icons::{self, Icon};
use crate::ui::theme::{self, color};
use crate::ui::widgets::{self};
use crate::views::ViewContext;
use crate::views::settings::controls::section;
use crate::views::settings::providers::{
    hairline, info_of, is_set_up, models_of, note, set_enabled,
};

const ROW: f32 = 56.0;
const BLEED: f32 = 14.0;

pub(super) fn list(ui: &mut Ui, cx: &mut ViewContext<'_>) {
    note(
        ui,
        "Keys are stored by the local service. rust-code only ever shows them masked.",
    );
    let (yours, more): (Vec<_>, Vec<_>) = ProviderKind::ALL
        .into_iter()
        .map(|kind| info_of(cx, kind))
        .partition(is_set_up);
    for (title, group) in [("your providers", yours), ("more providers", more)] {
        if group.is_empty() {
            continue;
        }
        ui.add_space(8.0);
        section(ui, title);
        ui.scope(|ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            for (i, info) in group.iter().enumerate() {
                provider_row(ui, cx, info, i + 1 == group.len());
            }
        });
    }
}

fn summary(info: &ProviderInfo, models: &str) -> (String, Color32) {
    if !info.enabled {
        return ("Turned off".into(), color::muted());
    }
    let host = info.base_url.split("://").last().unwrap_or_default();
    match &info.status {
        ProviderStatus::Checking => ("Checking the connection…".into(), color::secondary()),
        ProviderStatus::Failed(_) if !info.kind.needs_key() => {
            (format!("Not running on {host}"), color::muted())
        }
        ProviderStatus::Connected { .. } if !info.kind.needs_key() => {
            (format!("Running on {host}"), color::muted())
        }
        ProviderStatus::Failed(why) => (why.clone(), color::red()),
        ProviderStatus::Connected { .. } | ProviderStatus::NotConfigured => {
            (models.to_owned(), color::muted())
        }
    }
}

fn provider_row(ui: &mut Ui, cx: &mut ViewContext<'_>, info: &ProviderInfo, last: bool) {
    let kind = info.kind;
    let set_up = is_set_up(info);
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), ROW), Sense::hover());
    let wide = rect.expand2(vec2(BLEED, 0.0));
    let resp = ui.interact(
        wide,
        Id::unique(("provider", kind as usize)),
        Sense::click(),
    );
    resp.widget_info(|| WidgetInfo::labeled(Role::Button, true, kind.name()));
    let hot = resp.contains_pointer();
    let cy = rect.center().y;
    let p = ui.painter().clone();
    if hot {
        p.rect_filled(wide.shrink2(vec2(0.0, 2.0)), 10, color::selected());
    }
    if !last {
        hairline(&p, rect);
    }

    icons::paint(
        &p,
        Rect::from_center_size(pos2(rect.right() - 6.0, cy), Vec2::splat(13.0)),
        Icon::ChevronRight,
        if hot {
            color::secondary()
        } else {
            color::disabled()
        },
    );
    let mut right = rect.right() - 28.0;
    if set_up {
        let area = Rect::from_min_size(pos2(right - 38.0, cy - 11.0), vec2(38.0, 22.0));
        let mut spot = ui.new_child(UiBuilder::new().max_rect(area));
        if widgets::toggle(&mut spot, info.enabled, kind.name()).clicked() {
            set_enabled(cx, info, !info.enabled);
        }
        right = area.left() - 20.0;
        if let Some(key) = &info.key_hint {
            right -= p
                .text(
                    pos2(right, cy),
                    Align2::RIGHT_CENTER,
                    key,
                    theme::mono(12.0),
                    color::muted(),
                )
                .width();
        }
    } else {
        let label = if kind.needs_key() {
            "Add key"
        } else {
            "Set up"
        };
        right -= p
            .text(
                pos2(right, cy),
                Align2::RIGHT_CENTER,
                label,
                theme::sans(13.0),
                if hot {
                    color::text()
                } else {
                    color::secondary()
                },
            )
            .width();
    }

    let name = if info.enabled {
        color::text()
    } else {
        color::muted()
    };
    p.text(
        pos2(rect.left(), cy - 10.0),
        Align2::LEFT_CENTER,
        kind.name(),
        theme::medium(14.5),
        name,
    );
    let models: Vec<&str> = models_of(cx, kind).map(|m| m.name.as_str()).collect();
    let (text, tint) = summary(info, &models.join(", "));
    let room = right - 24.0 - rect.left();
    let line = widgets::truncated(&p, &text, theme::sans(12.5), tint, room);
    p.galley(
        pos2(rect.left(), cy + 10.0 - line.size().y / 2.0),
        line,
        tint,
    );

    if resp.on_hover_cursor(CursorIcon::PointingHand).clicked() {
        cx.state.settings.edit(Some(kind), &info.base_url);
        cx.state.settings.focus_key = !set_up;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn with(kind: ProviderKind, key: Option<&str>, status: ProviderStatus) -> ProviderInfo {
        ProviderInfo {
            key_hint: key.map(Into::into),
            status,
            ..ProviderInfo::new(kind)
        }
    }

    #[test]
    fn a_saved_key_makes_it_yours_even_when_rejected() {
        let failed = || ProviderStatus::Failed("no".into());
        assert!(is_set_up(&with(
            ProviderKind::OpenAi,
            Some("sk-…"),
            failed()
        )));
        assert!(!is_set_up(&ProviderInfo::new(ProviderKind::OpenAi)));
        assert!(!is_set_up(&with(ProviderKind::Local, None, failed())));
        let running = ProviderStatus::Connected { models: 1 };
        assert!(is_set_up(&with(ProviderKind::Local, None, running)));
    }

    #[test]
    fn rows_say_what_matters() {
        let connected = ProviderStatus::Connected { models: 2 };
        let mut info = with(ProviderKind::Google, Some("AIza…"), connected);
        assert_eq!(summary(&info, "Pro, Flash").0, "Pro, Flash");
        info.status = ProviderStatus::Failed("Key rejected".into());
        assert_eq!(
            summary(&info, "Pro, Flash"),
            ("Key rejected".into(), color::red())
        );
        info.enabled = false;
        assert_eq!(summary(&info, "Pro, Flash").0, "Turned off");
        let local = with(
            ProviderKind::Local,
            None,
            ProviderStatus::Failed("x".into()),
        );
        assert_eq!(summary(&local, "").0, "Not running on localhost:11434");
    }
}
