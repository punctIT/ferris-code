use std::time::Duration;

use eframe::egui::{
    Align, Align2, Color32, CornerRadius, Frame, Id, Layout, Margin, Painter, Rect, RichText,
    Sense, Stroke, Ui, Vec2, pos2, vec2,
};

use common::{Limit, LimitOf, ModelLimits, ProviderInfo, ProviderKind, ProviderUsage, Spent};

use crate::state::{Action, View};
use crate::ui::theme::{self, color};
use crate::ui::widgets;
use crate::views::ViewContext;
use crate::views::settings::controls::note;
use crate::views::settings::providers::is_set_up;

const READ_AGAIN: f64 = 15.0;
const TILE: Vec2 = vec2(112.0, 62.0);
const BARS: Vec2 = vec2(154.0, 62.0);
const ALMOST_GONE: f32 = 0.15;

pub(in crate::views::settings) fn show(ui: &mut Ui, cx: &mut ViewContext<'_>) {
    keep_reading(ui, cx);
    note(
        ui,
        "Counted on this computer from what each provider reports after an answer. One token is about three quarters of a word.",
    );
    let store = cx.store;
    let Some(usage) = &store.usage else {
        return;
    };
    let mut any = false;
    for used in usage {
        let info = store.provider(used.provider);
        let info = info.filter(|info| is_set_up(info) || !used.week().is_nothing());
        if let Some(info) = info {
            any = true;
            ui.add_space(14.0);
            provider(ui, info, used, in_this_session(cx, used.provider));
        }
    }
    if !any {
        ui.add_space(18.0);
        note(ui, "Nothing was used yet. Add a key in Providers to start.");
    }
}

fn keep_reading(ui: &Ui, cx: &mut ViewContext<'_>) {
    if cx.store.online() && cx.time >= cx.state.settings.usage_due {
        cx.state.settings.usage_due = cx.time + READ_AGAIN;
        cx.act(Action::ReadUsage);
    }
    let again = Duration::from_secs_f64(READ_AGAIN);
    ui.ctx().request_repaint_after(again);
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

fn provider(ui: &mut Ui, info: &ProviderInfo, used: &ProviderUsage, session: Option<Spent>) {
    Frame::new()
        .stroke(Stroke::new(1.0, color::border()))
        .corner_radius(12)
        .inner_margin(Margin::symmetric(18, 14))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.spacing_mut().item_spacing = Vec2::ZERO;
            title(ui, info);
            ui.add_space(12.0);
            ui.horizontal(|ui| {
                if let Some(session) = session {
                    tile(ui, "This session", session);
                }
                tile(ui, "Today", used.today());
                tile(ui, "Last 7 days", used.week());
                ui.with_layout(Layout::right_to_left(Align::Min), |ui| {
                    days(ui, used);
                });
            });
            ui.add_space(12.0);
            left(ui, info, &used.limits);
        });
}

fn title(ui: &mut Ui, info: &ProviderInfo) {
    let size = vec2(ui.available_width(), 22.0);
    ui.allocate_ui_with_layout(size, Layout::left_to_right(Align::Center), |ui| {
        let name = RichText::new(&info.name).font(theme::medium(15.0));
        ui.label(name.color(color::text()));
        if let Some(page) = &info.usage_page {
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let host = page.split('/').nth(2).unwrap_or(page);
                let link = RichText::new(format!("See your account at {host}"));
                let link = link.font(theme::sans(12.5)).color(color::accent_text());
                ui.hyperlink_to(link, page);
            });
        }
    });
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

fn requests(spent: Spent) -> String {
    match spent.requests {
        1 => "1 request".to_owned(),
        count => format!("{} requests", short(count.into())),
    }
}

fn split(spent: Spent) -> String {
    let mut text = format!(
        "{} sent, {} answered",
        short(spent.sent),
        short(spent.answered)
    );
    if spent.reused > 0 {
        text += &format!(
            ". {} of what was sent was remembered by the provider, which costs less.",
            short(spent.reused)
        );
    }
    text
}

fn days(ui: &mut Ui, used: &ProviderUsage) {
    const LABEL: f32 = 16.0;
    let (rect, _) = ui.allocate_exact_size(BARS, Sense::hover());
    let most = used.days.iter().map(|day| day.spent.tokens()).max();
    let most = most.unwrap_or(0).max(1) as f32;
    let step = rect.width() / used.days.len().max(1) as f32;
    let base = rect.bottom() - LABEL;
    let room = base - rect.top();
    for (i, day) in used.days.iter().enumerate() {
        let today = i + 1 == used.days.len();
        let column = Rect::from_min_size(
            pos2(rect.left() + step * i as f32, rect.top()),
            vec2(step, rect.height()),
        );
        let id = Id::unique(("usage-day", used.provider as usize, i));
        let resp = ui.interact(column, id, Sense::hover());
        let tokens = day.spent.tokens();
        let height = match tokens {
            0 => 2.0,
            tokens => (room * tokens as f32 / most).max(4.0),
        };
        let bar = Rect::from_min_max(
            pos2(column.center().x - 6.0, base - height),
            pos2(column.center().x + 6.0, base),
        );
        let round = CornerRadius {
            nw: 4,
            ne: 4,
            sw: 0,
            se: 0,
        };
        let p = ui.painter();
        let (round, tint) = match tokens {
            0 => (CornerRadius::ZERO, color::border()),
            _ if resp.hovered() => (round, color::accent_hover()),
            _ => (round, color::accent()),
        };
        p.rect_filled(bar, round, tint);
        p.text(
            pos2(column.center().x, rect.bottom()),
            Align2::CENTER_BOTTOM,
            day.day.chars().next().unwrap_or(' '),
            theme::mono(10.5),
            if today { color::text() } else { color::muted() },
        );
        let name = if today { "Today" } else { &day.day };
        let (tokens, requests) = (short(tokens), requests(day.spent));
        resp.on_hover_text(format!("{name}: {tokens} tokens, {requests}"));
    }
}

fn left(ui: &mut Ui, info: &ProviderInfo, models: &[ModelLimits]) {
    widgets::divider(ui, 0.0);
    ui.add_space(10.0);
    if !info.needs_key {
        note(ui, "It runs on your own computers, so there is no limit.");
        return;
    }
    if info.kind == ProviderKind::Google {
        note(
            ui,
            "Google doesn't tell apps how much of your limits is left. You can see it in your account.",
        );
        return;
    }
    let only_there = matches!(
        info.kind,
        ProviderKind::Mistral | ProviderKind::DeepSeek | ProviderKind::OpenRouter
    );
    if only_there {
        let place = format!(
            "You can see how much is left in your {} account.",
            info.name
        );
        note(ui, &place);
        return;
    }
    if models.iter().all(|model| model.limits.is_empty()) {
        note(ui, "What is left shows up here after the next answer.");
        return;
    }
    for (i, model) in models.iter().enumerate() {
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
    let untold = match info.kind {
        ProviderKind::Anthropic => {
            "Claude doesn't tell apps how much of your monthly budget is left. You can see it in your account."
        }
        ProviderKind::OpenAi => {
            "OpenAI doesn't tell apps how much credit is left. You can see it in your account."
        }
        _ => return,
    };
    ui.add_space(6.0);
    note(ui, untold);
}

fn meter(ui: &mut Ui, limit: Limit) {
    const BAR: Vec2 = vec2(190.0, 6.0);
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 26.0), Sense::hover());
    let p = ui.painter();
    let cy = rect.center().y;
    let what = match limit.of {
        LimitOf::RequestsPerDay => "Requests left today",
        LimitOf::RequestsPerMinute => "Requests left this minute",
        LimitOf::TokensPerMinute => "Tokens left this minute",
    };
    p.text(
        rect.left_center(),
        Align2::LEFT_CENTER,
        what,
        theme::sans(13.0),
        color::text_row(),
    );
    let share = limit.left as f32 / limit.most.max(1) as f32;
    let low = share < ALMOST_GONE;
    let bar = Rect::from_min_size(pos2(rect.right() - BAR.x, cy - BAR.y / 2.0), BAR);
    let fill = if low {
        color::yellow()
    } else {
        color::accent()
    };
    fill_bar(p, bar, share, fill);
    let mut text = format!("{} of {}", short(limit.left), short(limit.most));
    if low {
        text = format!("Almost used up, {text}");
    }
    p.text(
        pos2(bar.left() - 14.0, cy),
        Align2::RIGHT_CENTER,
        text,
        theme::mono(12.5),
        if low {
            color::yellow()
        } else {
            color::secondary()
        },
    );
}

fn fill_bar(p: &Painter, bar: Rect, share: f32, tint: Color32) {
    p.rect_filled(bar, 3, color::border());
    let mut filled = bar;
    filled.set_width(bar.width() * share.clamp(0.0, 1.0));
    if filled.width() >= 1.0 {
        p.rect_filled(filled, 3, tint);
    }
}

pub(in crate::views) fn short(count: u64) -> String {
    let (value, unit) = match count {
        0..1_000 => return count.to_string(),
        1_000..999_500 => (count as f64 / 1e3, "k"),
        _ => (count as f64 / 1e6, "M"),
    };
    if value < 99.95 {
        let text = format!("{value:.1}");
        format!("{}{unit}", text.trim_end_matches(".0"))
    } else {
        format!("{value:.0}{unit}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn big_numbers_are_written_short() {
        let cases = [
            (0, "0"),
            (999, "999"),
            (1_000, "1k"),
            (12_440, "12.4k"),
            (200_000, "200k"),
            (999_499, "999k"),
            (999_999, "1M"),
            (2_340_000, "2.3M"),
        ];
        for (count, expected) in cases {
            assert_eq!(short(count), expected);
        }
    }

    #[test]
    fn what_was_reused_is_said_only_when_there_is_some() {
        let mut spent = Spent {
            requests: 1,
            sent: 1500,
            reused: 0,
            answered: 20,
        };
        assert_eq!(split(spent), "1.5k sent, 20 answered");
        spent.reused = 1000;
        assert!(split(spent).contains("1k of what was sent"));
        assert_eq!(requests(spent), "1 request");
    }
}
