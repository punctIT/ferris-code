use eframe::egui::{Ui, vec2};

use common::{Limit, LimitOf, ModelInfo, ModelLimits, Spent};

use crate::state::store::OpenSession;
use crate::state::{Action, SettingsPage};
use crate::ui::theme::color;
use crate::views::ViewContext;
use crate::views::settings::usage::keep_reading;
use crate::views::settings::usage::wording::{amount, brief, is_low, short, what_of};
use crate::views::side_panels::details::{bar, info_row, value_colored};

const SOON: f64 = 15.0;
const IN_A_WHILE: f64 = 120.0;
const ROOM_FOR_BAR: f32 = 262.0;

pub(in crate::views::side_panels::details) fn row(
    ui: &mut Ui,
    cx: &mut ViewContext<'_>,
    open: &OpenSession,
) {
    let store = cx.store;
    let model = store.model(&cx.choice().model);
    let limits = model.and_then(|model| {
        let used = store.usage_of(model.provider)?;
        used.limits_of(&model.name)
    });
    let main = limits.and_then(ModelLimits::main);
    if let Some(every) = reads_every(store.usage.is_some(), main) {
        keep_reading(ui, cx, every);
    }
    let mut spent = Spent::default();
    for on in &open.details.spent {
        spent += on.spent;
    }
    let wide = ui.available_width() >= ROOM_FOR_BAR;
    let row = info_row(ui, "Usage", true, |p, right, cy| {
        let Some(limit) = main else {
            let tokens = format!("{} tokens", short(spent.tokens()));
            value_colored(p, right, cy, &tokens, color::muted());
            return;
        };
        let (text, fill) = if is_low(limit) {
            (color::yellow(), color::yellow())
        } else {
            (color::muted(), color::secondary())
        };
        let left = value_colored(p, right, cy, &brief(limit), text);
        if wide {
            bar(p, left, cy, limit.share(), fill);
        }
    });
    if row.clicked() {
        cx.act(Action::OpenSettings(Some(SettingsPage::Usage)));
    }
    row.on_hover_ui(|ui| {
        ui.spacing_mut().item_spacing = vec2(0.0, 3.0);
        for line in in_full(model, limits, spent) {
            ui.label(line);
        }
    });
}

fn reads_every(known: bool, main: Option<Limit>) -> Option<f64> {
    match main {
        _ if !known => Some(SOON),
        Some(limit) if limit.left >= limit.most => None,
        Some(limit) if limit.of == LimitOf::RequestsPerDay => Some(IN_A_WHILE),
        Some(_) => Some(SOON),
        None => None,
    }
}

fn in_full(model: Option<&ModelInfo>, limits: Option<&ModelLimits>, spent: Spent) -> Vec<String> {
    let told = limits.filter(|limits| !limits.limits.is_empty());
    let name = told.and(model).map(|model| model.name.clone());
    let limits = told.iter().flat_map(|limits| &limits.limits);
    let limits = limits.map(|limit| format!("{}: {}", what_of(limit.of), amount(*limit)));
    let session = format!("Used in this session: {} tokens", short(spent.tokens()));
    name.into_iter().chain(limits).chain([session]).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_is_read_again_only_while_it_can_change() {
        let limit = |of, left| Limit {
            of,
            most: 100,
            left,
            full_in: 10,
        };
        let day = |left| Some(limit(LimitOf::RequestsPerDay, left));
        assert_eq!(reads_every(false, None), Some(SOON));
        assert_eq!(reads_every(true, None), None);
        assert_eq!(reads_every(true, day(100)), None);
        assert_eq!(reads_every(true, day(99)), Some(IN_A_WHILE));
        let minute = Some(limit(LimitOf::TokensPerMinute, 99));
        assert_eq!(reads_every(true, minute), Some(SOON));
    }

    #[test]
    fn everything_known_is_told_on_hover() {
        let limits = ModelLimits {
            model: "Fast".into(),
            limits: vec![limit()],
        };
        let spent = Spent {
            sent: 1500,
            ..Spent::default()
        };
        let session = "Used in this session: 1.5k tokens";
        assert_eq!(in_full(None, None, spent), [session]);
        let told = in_full(None, Some(&limits), spent);
        assert_eq!(told, ["Requests left today: 84 of 100", session]);
    }

    fn limit() -> Limit {
        Limit {
            of: LimitOf::RequestsPerDay,
            most: 100,
            left: 84,
            full_in: 0,
        }
    }
}
