use eframe::egui::{
    Align, Align2, CursorIcon, Frame, Id, Layout, Margin, Rect, RichText, Role, Sense, Stroke, Ui,
    UiBuilder, Vec2, WidgetInfo, pos2, vec2,
};

use common::{ProviderInfo, ProviderKind, ProviderUsage, Spent};

use crate::state::View;
use crate::ui::icons::{self, Icon};
use crate::ui::motion;
use crate::ui::theme::{self, color};
use crate::ui::widgets::{self, IconButton};
use crate::views::ViewContext;
use crate::views::settings::usage::days::days;
use crate::views::settings::usage::left::what_is_left;
use crate::views::settings::usage::wording::{brief, requests, short, split};

const HEAD: f32 = 28.0;
const TILE: Vec2 = vec2(112.0, 62.0);

pub(super) fn card(
    ui: &mut Ui,
    cx: &mut ViewContext<'_>,
    info: &ProviderInfo,
    used: &ProviderUsage,
) {
    let kind = info.kind;
    let id = Id::unique(("usage-card", kind));
    let open = !cx.state.prefs.usage.folded.contains(&kind);
    let openness = motion::unfolded(ui.ctx(), id, open, cx.state.reduce_motion);
    Frame::new()
        .stroke(Stroke::new(1.0, color::border()))
        .corner_radius(12)
        .inner_margin(Margin::symmetric(18, 11))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.spacing_mut().item_spacing = Vec2::ZERO;
            head(ui, cx, info, used, openness);
            widgets::fold(ui, id.with("body"), openness, |ui| {
                body(ui, cx, info, used);
            });
        });
}

fn head(
    ui: &mut Ui,
    cx: &mut ViewContext<'_>,
    info: &ProviderInfo,
    used: &ProviderUsage,
    openness: f32,
) {
    let size = vec2(ui.available_width(), HEAD);
    let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
    resp.widget_info(|| WidgetInfo::labeled(Role::Button, true, format!("{} usage", info.name)));
    let resp = resp.on_hover_cursor(CursorIcon::PointingHand);
    let p = ui.painter();
    let name = p.text(
        rect.left_center(),
        Align2::LEFT_CENTER,
        &info.name,
        theme::medium(15.0),
        color::text(),
    );
    let chevron = pos2(name.right() + 14.0, rect.center().y);
    let chevron = Rect::from_center_size(chevron, Vec2::splat(12.0));
    let tint = if resp.hovered() {
        color::secondary()
    } else {
        color::muted()
    };
    icons::chevron(p, chevron, openness, tint);
    let around = UiBuilder::new()
        .max_rect(rect)
        .layout(Layout::right_to_left(Align::Center));
    ui.scope_builder(around, |ui| {
        ui.spacing_mut().item_spacing.x = 10.0;
        let hidden = cx.state.prefs.usage.hidden.contains(&info.kind);
        let (icon, label) = if hidden {
            (Icon::Eye, "Always show")
        } else {
            (Icon::EyeOff, "Hide")
        };
        let eye = IconButton::new(icon, label)
            .size(HEAD, 15.0)
            .color(color::muted());
        if ui.add(eye).clicked() {
            cx.state.prefs.usage.turn_hidden(info.kind);
        }
        if openness < 0.5 {
            let words = RichText::new(in_brief(cx, used)).font(theme::mono(12.5));
            ui.label(words.color(color::secondary()));
        } else if let Some(page) = &info.usage_page {
            let host = page.split('/').nth(2).unwrap_or(page);
            let link = RichText::new(format!("See your account at {host}"));
            let link = link.font(theme::sans(12.5)).color(color::accent_text());
            ui.hyperlink_to(link, page);
        }
    });
    if resp.clicked() {
        cx.state.prefs.usage.turn_folded(info.kind);
    }
}

fn in_brief(cx: &ViewContext<'_>, used: &ProviderUsage) -> String {
    let chosen = cx.store.model(&cx.choice().model);
    let chosen = chosen.filter(|model| model.provider == used.provider);
    let limits = chosen.and_then(|model| used.limits_of(&model.name));
    match limits.and_then(|limits| limits.main()) {
        Some(limit) => brief(limit),
        None => format!("{} tokens today", short(used.today().tokens())),
    }
}

fn body(ui: &mut Ui, cx: &ViewContext<'_>, info: &ProviderInfo, used: &ProviderUsage) {
    ui.add_space(9.0);
    ui.horizontal(|ui| {
        if let Some(session) = in_this_session(cx, info.kind) {
            tile(ui, "This session", session);
        }
        tile(ui, "Today", used.today());
        tile(ui, "Last 7 days", used.week());
        ui.with_layout(Layout::right_to_left(Align::Min), |ui| {
            days(ui, used);
        });
    });
    ui.add_space(12.0);
    what_is_left(ui, cx, info, &used.limits);
    ui.add_space(3.0);
}

fn in_this_session(cx: &ViewContext<'_>, provider: ProviderKind) -> Option<Spent> {
    let open = cx.store.open.as_ref()?;
    if cx.state.view != View::Session(open.summary.id) {
        return None;
    }
    let mut spent = open.details.spent.iter();
    let known = spent.find(|on| on.provider == provider);
    Some(known.map(|on| on.spent).unwrap_or_default())
}

fn tile(ui: &mut Ui, what: &str, spent: Spent) {
    let (rect, resp) = ui.allocate_exact_size(TILE, Sense::hover());
    let p = ui.painter();
    let left = rect.left();
    let line = |y: f32, text: String, font, tint| {
        p.text(
            pos2(left, rect.top() + y),
            Align2::LEFT_TOP,
            text,
            font,
            tint,
        )
    };
    line(0.0, what.to_owned(), theme::sans(12.5), color::muted());
    let tokens = short(spent.tokens());
    let number = line(18.0, tokens, theme::medium(20.0), color::text());
    p.text(
        pos2(number.right() + 5.0, number.bottom() - 3.0),
        Align2::LEFT_BOTTOM,
        "tokens",
        theme::sans(12.0),
        color::muted(),
    );
    line(45.0, requests(spent), theme::sans(12.5), color::secondary());
    if !spent.is_nothing() {
        resp.on_hover_text(split(spent));
    }
}
