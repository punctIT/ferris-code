use eframe::egui::{Align2, Color32, Id, Painter, Rect, RichText, Sense, Ui, Vec2, pos2, vec2};

use common::{Limit, ModelLimits, ProviderInfo, ProviderKind};

use crate::ui::theme::{self, color};
use crate::ui::widgets;
use crate::views::ViewContext;
use crate::views::settings::controls::note;
use crate::views::settings::usage::wording::{amount, is_low, what_of};
use crate::views::settings::usage::{show_more, shows_all};

const FIRST: usize = 2;

pub(super) fn what_is_left(
    ui: &mut Ui,
    cx: &ViewContext<'_>,
    info: &ProviderInfo,
    models: &[ModelLimits],
) {
    widgets::divider(ui, 0.0);
    ui.add_space(10.0);
    if let Some(why) = never_told(info) {
        note(ui, &why);
        return;
    }
    let chosen = cx.store.model(&cx.choice().model);
    let chosen = chosen.filter(|model| model.provider == info.kind);
    let mut told: Vec<_> = models.iter().filter(|m| !m.limits.is_empty()).collect();
    if told.is_empty() {
        note(ui, "What is left shows up here after the next answer.");
        return;
    }
    told.sort_by_key(|limits| chosen.is_none_or(|model| model.name != limits.model));
    let id = Id::unique(("usage-models", info.kind));
    let shown = if shows_all(ui, id) { told.len() } else { FIRST };
    for (i, model) in told.iter().take(shown).enumerate() {
        of_model(ui, i, model);
    }
    if told.len() > FIRST {
        show_more(ui, id, told.len() - FIRST);
    }
    if let Some(rest) = also_untold(info.kind) {
        ui.add_space(6.0);
        note(ui, rest);
    }
}

fn never_told(info: &ProviderInfo) -> Option<String> {
    if info.own.is_some() {
        return Some(format!("{} doesn't tell how much is left.", info.name));
    }
    if info.plan.is_some() {
        return Some(format!(
            "{} doesn't tell apps how much of your plan is left. You can see it in your account.",
            info.name
        ));
    }
    if !info.needs_key {
        return Some("It runs on your own computers, so there is no limit.".into());
    }
    match info.kind {
        ProviderKind::Google => Some(
            "Google doesn't tell apps how much of your limits is left. You can see it in your account.".into(),
        ),
        ProviderKind::Mistral | ProviderKind::DeepSeek | ProviderKind::OpenRouter => Some(format!(
            "You can see how much is left in your {} account.",
            info.name
        )),
        _ => None,
    }
}

fn also_untold(kind: ProviderKind) -> Option<&'static str> {
    match kind {
        ProviderKind::Anthropic => Some(
            "Claude doesn't tell apps how much of your monthly budget is left. You can see it in your account.",
        ),
        ProviderKind::OpenAi => Some(
            "OpenAI doesn't tell apps how much credit is left. You can see it in your account.",
        ),
        _ => None,
    }
}

fn of_model(ui: &mut Ui, i: usize, model: &ModelLimits) {
    if i > 0 {
        ui.add_space(8.0);
    }
    let name = RichText::new(&model.model).font(theme::mono(12.0));
    ui.label(name.color(color::muted()));
    ui.add_space(2.0);
    for limit in &model.limits {
        meter(ui, *limit);
    }
}

fn meter(ui: &mut Ui, limit: Limit) {
    const BAR: Vec2 = vec2(190.0, 6.0);
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 26.0), Sense::hover());
    let p = ui.painter();
    let cy = rect.center().y;
    p.text(
        rect.left_center(),
        Align2::LEFT_CENTER,
        what_of(limit.of),
        theme::sans(13.0),
        color::text_row(),
    );
    let low = is_low(limit);
    let bar = Rect::from_min_size(pos2(rect.right() - BAR.x, cy - BAR.y / 2.0), BAR);
    let (fill, tint) = if low {
        (color::yellow(), color::yellow())
    } else {
        (color::accent(), color::secondary())
    };
    fill_bar(p, bar, limit.share(), fill);
    let mut text = amount(limit);
    if low {
        text = format!("Almost used up, {text}");
    }
    let at = pos2(bar.left() - 14.0, cy);
    p.text(at, Align2::RIGHT_CENTER, text, theme::mono(12.5), tint);
}

fn fill_bar(p: &Painter, bar: Rect, share: f32, tint: Color32) {
    p.rect_filled(bar, 3, color::border());
    let mut filled = bar;
    filled.set_width(bar.width() * share);
    if filled.width() >= 1.0 {
        p.rect_filled(filled, 3, tint);
    }
}
