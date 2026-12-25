use eframe::egui::{
    Align2, Color32, CursorIcon, Id, Rect, Role, Sense, Ui, UiBuilder, Vec2, WidgetInfo, pos2, vec2,
};

use common::{ProviderInfo, ProviderStatus};

use crate::state::OwnForm;
use crate::ui::icons::{self, Icon};
use crate::ui::motion::frame_pacing;
use crate::ui::theme::{self, color};
use crate::ui::widgets::{self};
use crate::views::ViewContext;
use crate::views::frame::connection;
use crate::views::settings::controls::{hairline, note, section};
use crate::views::settings::providers::{is_set_up, models_of, set_enabled};

const ROW: f32 = 56.0;
const BLEED: f32 = 14.0;
const MODELS_THAT_FIT: usize = 12;

const KEYS: &str = if cfg!(windows) {
    "Keys are kept in Windows Credential Manager, never in a file, and only shown masked."
} else {
    "Keys are kept in the password store of your system, never in a file, and only shown masked."
};

pub(super) fn list(ui: &mut Ui, cx: &mut ViewContext<'_>) {
    note(ui, KEYS);
    if !cx.store.ready() {
        placeholder(ui, cx);
        return;
    }
    ui.add_space(6.0);
    if widgets::Button::strong("Add your own").show(ui).clicked() {
        cx.state.settings.edit(None, "");
        cx.state.settings.own = Some(OwnForm::empty());
    }
    let store = cx.store;
    let (yours, more): (Vec<_>, Vec<_>) = {
        let with_keys = store.providers.iter().filter(|p| p.plan.is_none());
        with_keys.partition(|p| is_set_up(p))
    };
    let others = if yours.is_empty() {
        "available"
    } else {
        "more providers"
    };
    for (title, group) in [("your providers", yours), (others, more)] {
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

pub(super) fn placeholder(ui: &mut Ui, cx: &ViewContext<'_>) {
    ui.add_space(24.0);
    let shimmer = connection::shimmer(cx, 0.0);
    for share in [0.24, 0.32, 0.2, 0.28] {
        let size = vec2(ui.available_width(), ROW);
        let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
        let bar = |y: f32, w: f32, h: f32| {
            let size = vec2(rect.width() * w, h);
            shimmer.bar(
                ui.painter(),
                Rect::from_min_size(rect.min + vec2(0.0, y), size),
            );
        };
        bar(12.0, share, 12.0);
        bar(33.0, share * 1.9, 9.0);
    }
    frame_pacing::next_frame(ui.ctx(), frame_pacing::CALM);
}

fn summary(info: &ProviderInfo, models: &str) -> (String, Color32) {
    if !info.enabled {
        return ("Turned off".into(), color::muted());
    }
    let local = !info.needs_key && info.own.is_none();
    let place = if info.base_url == info.default_url {
        "on this computer"
    } else {
        "at the address you set"
    };
    match &info.status {
        ProviderStatus::Checking => ("Checking the connection…".into(), color::secondary()),
        ProviderStatus::Unreachable(_) if local => (format!("Not running {place}"), color::muted()),
        ProviderStatus::Connected { .. } if local => (format!("Running {place}"), color::muted()),
        ProviderStatus::Unreachable(why) => (why.clone(), color::yellow()),
        ProviderStatus::Failed(why) => (why.clone(), color::red()),
        ProviderStatus::NotConfigured if models.is_empty() && info.needs_key => {
            ("Needs an API key".into(), color::muted())
        }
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
    let resp = ui.interact(wide, Id::unique(("provider", kind)), Sense::click());
    resp.widget_info(|| WidgetInfo::labeled(Role::Button, true, &info.name));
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
        if widgets::toggle(&mut spot, info.enabled, &info.name).clicked() {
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
        let label = if info.needs_key { "Add key" } else { "Set up" };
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
        &info.name,
        theme::medium(14.5),
        name,
    );
    let models = models_of(cx, kind).map(|m| m.name.as_str());
    let models: Vec<&str> = models.take(MODELS_THAT_FIT).collect();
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
        cx.state.settings.own = info.own.as_ref().map(|_| OwnForm::of(info));
        cx.state.settings.focus_key = !set_up;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use common::{OwnProvider, ProviderKind};

    fn with(kind: ProviderKind, key: Option<&str>, status: ProviderStatus) -> ProviderInfo {
        ProviderInfo {
            key_hint: key.map(Into::into),
            status,
            kind,
            name: "Name".into(),
            label: "name".into(),
            needs_key: kind != ProviderKind::Local,
            takes_key: kind != ProviderKind::Local,
            key_placeholder: String::new(),
            key_page: None,
            usage_page: None,
            plan: None,
            default_url: "http://localhost:11434/v1".into(),
            enabled: true,
            base_url: "http://localhost:11434/v1".into(),
            own: None,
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
        assert!(!is_set_up(&with(
            ProviderKind::OpenAi,
            None,
            ProviderStatus::NotConfigured
        )));
        let away = ProviderStatus::Unreachable("no".into());
        assert!(!is_set_up(&with(ProviderKind::Local, None, away)));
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
        let mut local = with(
            ProviderKind::Local,
            None,
            ProviderStatus::Unreachable("x".into()),
        );
        assert_eq!(summary(&local, "").0, "Not running on this computer");
        assert!(!is_set_up(&local));
        local.base_url = "http://192.168.1.20:11434/v1".into();
        assert_eq!(summary(&local, "").0, "Not running at the address you set");
        assert!(is_set_up(&local));
    }

    #[test]
    fn your_own_provider_is_told_like_the_ones_on_the_web() {
        let kind = ProviderKind::Own(1);
        let mut own = with(kind, None, ProviderStatus::Connected { models: 2 });
        (own.needs_key, own.own) = (false, Some(OwnProvider::default()));
        assert_eq!(summary(&own, "Big, Small").0, "Big, Small");
        own.status = ProviderStatus::Unreachable("Can't reach it".into());
        assert_eq!(
            summary(&own, "Big"),
            ("Can't reach it".into(), color::yellow())
        );
        assert!(is_set_up(&own));
    }
}
