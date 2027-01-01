use common::client::store::OpenSession;

use crate::desk::Desk;
use crate::look::{colors, ink};
use crate::panels::details::Section;
use crate::text::width::cut;
use crate::text::{Row, Run};

pub fn context(desk: &Desk, open: &OpenSession, width: usize) -> Section {
    let used = open.details.context_used;
    let choice = desk.choice();
    let model = desk.store.model(&choice.model);
    let limits = model.and_then(|model| {
        let usage = desk.store.usage_of(model.provider)?;
        usage.limits_of(&model.id)?.main()
    });
    let left = limits.map(|limit| format!("limit {:.0}% left", limit.share() * 100.0));
    let spent: u64 = open.details.spent.iter().map(|on| on.spent.tokens()).sum();
    let spent = (spent > 0).then(|| format!("{} tokens", tokens(spent)));
    let words: Vec<String> = spent.into_iter().chain(left).collect();
    let mut rows = vec![bar(used, width)];
    if !words.is_empty() {
        let words = cut(&words.join(" · "), width);
        rows.push(Row::of(words, ink(colors().muted)));
    }
    Section::new("Context", format!("{:.0}%", used * 100.0), rows)
}

fn bar(share: f32, width: usize) -> Row {
    let p = colors();
    let share = share.clamp(0.0, 1.0);
    let full = (share * width as f32).round() as usize;
    let color = match share {
        share if share > 0.9 => p.red,
        share if share > 0.7 => p.yellow,
        _ => p.accent,
    };
    Row::new(vec![
        Run::new("━".repeat(full), ink(color)),
        Run::new("━".repeat(width - full), ink(p.border)),
    ])
}

pub fn tokens(count: u64) -> String {
    let (value, unit) = match count {
        0..1_000 => return count.to_string(),
        1_000..999_950 => (count as f64 / 1e3, "k"),
        _ => (count as f64 / 1e6, "M"),
    };
    let text = format!("{value:.1}");
    format!("{}{unit}", text.trim_end_matches(".0"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn big_numbers_are_short() {
        assert_eq!(tokens(999), "999");
        assert_eq!(tokens(21_000), "21k");
        assert_eq!(tokens(1_540), "1.5k");
        assert_eq!(tokens(999_990), "1M");
        assert_eq!(tokens(2_340_000), "2.3M");
    }
}
