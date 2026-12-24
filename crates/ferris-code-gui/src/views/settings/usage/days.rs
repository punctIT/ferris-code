use eframe::egui::{Align2, CornerRadius, Id, Rect, Sense, Ui, Vec2, pos2, vec2};

use common::ProviderUsage;

use crate::ui::theme::{self, color};
use crate::views::settings::usage::wording::{requests, short};

const BARS: Vec2 = vec2(154.0, 62.0);

pub(super) fn days(ui: &mut Ui, used: &ProviderUsage) {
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
