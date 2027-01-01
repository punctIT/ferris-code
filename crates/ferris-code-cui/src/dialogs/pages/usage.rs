use common::{Limit, LimitOf, ProviderUsage, Spent};

use crate::desk::{Action, Desk};
use crate::dialogs::pages::none;
use crate::look::{bold, colors, ink};
use crate::panels::details::tokens;
use crate::text::{Row, Run};

const DAYS: [char; 8] = ['▁', '▂', '▃', '▄', '▅', '▆', '▇', '█'];
const BAR: usize = 24;
const FEW: f32 = 0.15;

pub fn rows(desk: &Desk, _: usize) -> Vec<Row> {
    let Some(usage) = &desk.store.usage else {
        return vec![none("Counting…")];
    };
    let mut rows = Vec::new();
    for usage in usage {
        if usage.week().is_nothing() && usage.limits.iter().all(|m| m.limits.is_empty()) {
            continue;
        }
        if !rows.is_empty() {
            rows.push(Row::default());
        }
        of_provider(desk, usage, &mut rows);
    }
    if rows.is_empty() {
        rows.push(none("Nothing was used in the last 7 days."));
    }
    rows
}

fn of_provider(desk: &Desk, usage: &ProviderUsage, rows: &mut Vec<Row>) {
    let p = colors();
    let info = desk.store.provider(usage.provider);
    let name = info.map_or("Provider", |info| info.name.as_str());
    let mut head = Row::new(vec![
        Run::new(name, bold(p.strong)),
        Run::new("   ", ink(p.muted)),
        Run::new(week(usage), ink(p.accent)),
    ]);
    if let Some(page) = info.and_then(|info| info.usage_page.clone()) {
        let look = Run::new("  [ See it in your account ]", ink(p.accent_text));
        head.runs.push(look.doing(Action::OpenLink(page)));
    }
    rows.push(head);
    rows.push(spent("today      ", usage.today()));
    rows.push(spent("last 7 days", usage.week()));
    let known = usage.limits.iter().filter(|model| !model.limits.is_empty());
    for model in known {
        rows.push(Row::of(format!("  {}", model.model), ink(p.secondary)));
        rows.extend(model.limits.iter().map(|limit| left(*limit)));
    }
}

fn week(usage: &ProviderUsage) -> String {
    let most = usage.days.iter().map(|day| day.spent.tokens()).max();
    let most = most.unwrap_or(0).max(1);
    let level = |tokens: u64| {
        let place = tokens.saturating_mul(7).div_ceil(most) as usize;
        DAYS[place.min(DAYS.len() - 1)]
    };
    usage
        .days
        .iter()
        .map(|day| level(day.spent.tokens()))
        .collect()
}

fn spent(when: &str, spent: Spent) -> Row {
    let p = colors();
    let requests = match spent.requests {
        1 => "1 request".to_owned(),
        count => format!("{count} requests"),
    };
    let mut parts = format!(
        "   {requests}, {} sent, {} answered",
        tokens(spent.sent),
        tokens(spent.answered)
    );
    if spent.reused > 0 {
        parts += &format!(", {} remembered", tokens(spent.reused));
    }
    Row::new(vec![
        Run::new(format!("  {when}  "), ink(p.muted)),
        Run::new(format!("{:>7} tokens", tokens(spent.tokens())), ink(p.text)),
        Run::new(parts, ink(p.muted)),
    ])
}

fn left(limit: Limit) -> Row {
    let p = colors();
    let what = match limit.of {
        LimitOf::RequestsPerDay => "Requests left today     ",
        LimitOf::RequestsPerMinute => "Requests left this minute",
        LimitOf::TokensPerMinute => "Tokens left this minute ",
    };
    let share = limit.share();
    let full = (share * BAR as f32).round() as usize;
    let color = if share < FEW { p.red } else { p.accent };
    let amount = format!("  {} of {}", tokens(limit.left), tokens(limit.most));
    Row::new(vec![
        Run::new(format!("    {what:26}"), ink(p.muted)),
        Run::new("━".repeat(full), ink(color)),
        Run::new("━".repeat(BAR - full), ink(p.border)),
        Run::new(amount, ink(p.secondary)),
    ])
}
