mod card;
mod days;
mod left;
pub(in crate::views) mod wording;

use std::time::Duration;

use eframe::egui::{Id, Ui};

use common::{ProviderInfo, ProviderUsage};

use crate::state::Action;
use crate::ui::theme::{self, color};
use crate::ui::widgets;
use crate::views::ViewContext;
use crate::views::settings::controls::note;
use crate::views::settings::providers::is_set_up;
use crate::views::settings::usage::card::card;

const READ_AGAIN: f64 = 15.0;

pub(super) fn show(ui: &mut Ui, cx: &mut ViewContext<'_>) {
    keep_reading(ui, cx, READ_AGAIN);
    note(
        ui,
        "Counted on this computer from what each provider reports after an answer. One token is about three quarters of a word.",
    );
    let store = cx.store;
    let Some(usage) = &store.usage else {
        return;
    };
    let known = usage.iter().filter_map(|used| {
        let info = store.provider(used.provider)?;
        let matters = is_set_up(info) || !used.week().is_nothing();
        matters.then_some((info, used))
    });
    let hidden = &cx.state.prefs.usage.hidden;
    let (hidden, shown): (Vec<_>, Vec<_>) =
        known.partition(|(info, _)| hidden.contains(&info.kind));
    if hidden.is_empty() && shown.is_empty() {
        ui.add_space(18.0);
        note(ui, "Nothing was used yet. Add a key in Providers to start.");
        return;
    }
    cards(ui, cx, &shown);
    if hidden.is_empty() {
        return;
    }
    let id = Id::unique("usage-hidden");
    if shows_all(ui, id) {
        cards(ui, cx, &hidden);
    }
    show_more(ui, id, hidden.len());
}

fn cards(ui: &mut Ui, cx: &mut ViewContext<'_>, all: &[(&ProviderInfo, &ProviderUsage)]) {
    for (info, used) in all {
        ui.add_space(14.0);
        card(ui, cx, info, used);
    }
}

fn shows_all(ui: &Ui, id: Id) -> bool {
    ui.data(|data| data.get_temp(id)).unwrap_or(false)
}

fn show_more(ui: &mut Ui, id: Id, count: usize) {
    let all = shows_all(ui, id);
    let text = if all {
        "Show less".to_owned()
    } else {
        format!("Show more ({count})")
    };
    ui.add_space(8.0);
    let font = theme::sans(13.0);
    if widgets::text_button(ui, &text, font, color::secondary(), &text).clicked() {
        ui.data_mut(|data| data.insert_temp(id, !all));
    }
}

pub(in crate::views) fn keep_reading(ui: &Ui, cx: &mut ViewContext<'_>, every: f64) {
    if !cx.store.online() {
        return;
    }
    let read = cx.state.settings.usage_read;
    let due = read.map_or(cx.time, |read| read + every);
    if cx.time >= due {
        cx.state.settings.usage_read = Some(cx.time);
        cx.act(Action::ReadUsage);
    }
    let wait = if cx.time >= due { every } else { due - cx.time };
    ui.ctx()
        .request_repaint_after(Duration::from_secs_f64(wait));
}
