mod lists;
pub(in crate::views) mod parts;

use eframe::egui::{Align2, Color32, Painter, Pos2, Rect, Response, Ui, Vec2};

use common::Spent;

use crate::state::store::OpenSession;
use crate::state::{Action, SettingsPage};
use crate::ui::icons::{self, Icon};
use crate::ui::theme::{self, color};
use crate::ui::widgets;
use crate::views::ViewContext;
use crate::views::settings::providers::usage;
use crate::views::side_panels::details::lists::agents::agents;
use crate::views::side_panels::details::lists::changes::changes;
use crate::views::side_panels::details::lists::processes::processes;
use crate::views::side_panels::details::lists::servers::servers;

pub fn show(ui: &mut Ui, cx: &mut ViewContext<'_>, open: &OpenSession) {
    let d = &open.details;
    ui.spacing_mut().item_spacing.y = 0.0;
    ui.add_space(8.0);

    info_row(ui, "Environment", true, |p, right, cy| {
        value(p, right, cy, &d.environment);
    });
    widgets::divider(ui, 8.0);
    let providers = info_row(ui, "Providers", true, |p, right, cy| {
        value(
            p,
            right,
            cy,
            &format!("{} connected", d.providers_connected),
        );
    });
    if providers.clicked() {
        cx.act(Action::OpenSettings(Some(SettingsPage::Providers)));
    }
    widgets::divider(ui, 8.0);
    info_row(ui, "Context", false, |p, right, cy| {
        let pct = (d.context_used.clamp(0.0, 1.0) * 100.0).round();
        let x = value(p, right, cy, &format!("{pct}%"));
        let bar = Rect::from_min_size(Pos2::new(x - 8.0 - 64.0, cy - 2.0), Vec2::new(64.0, 4.0));
        p.rect_filled(bar, 2, color::border());
        let mut fill = bar;
        fill.set_width(64.0 * d.context_used.clamp(0.0, 1.0));
        p.rect_filled(fill, 2, color::secondary());
    });

    widgets::divider(ui, 8.0);
    let mut spent = Spent::default();
    for on in &d.spent {
        spent += on.spent;
    }
    let used = info_row(ui, "Used", true, |p, right, cy| {
        let tokens = usage::short(spent.tokens());
        value(p, right, cy, &format!("{tokens} tokens"));
    });
    if used.clicked() {
        cx.act(Action::OpenSettings(Some(SettingsPage::Usage)));
    }

    agents(ui, cx, open);
    servers(ui, cx, open);
    processes(ui, cx, open);
    changes(ui, cx, open);
}

pub fn duration(secs: u64) -> String {
    match secs {
        0..60 => format!("{secs}s"),
        60..3600 => format!("{}m {:02}s", secs / 60, secs % 60),
        _ => format!("{}h {:02}m", secs / 3600, secs % 3600 / 60),
    }
}

fn info_row(
    ui: &mut Ui,
    label: &str,
    chevron: bool,
    right: impl FnOnce(&Painter, f32, f32),
) -> Response {
    widgets::row(ui, 48.0, label, |p, rect, _| {
        let cy = rect.center().y;
        let g = p.layout_no_wrap(label.to_owned(), theme::sans(14.0), color::text());
        let w = g.size().x;
        p.galley(
            Pos2::new(rect.left() + 8.0, cy - g.size().y / 2.0),
            g,
            color::text(),
        );
        if chevron {
            icons::paint(
                p,
                Rect::from_center_size(
                    Pos2::new(rect.left() + 8.0 + w + 6.0 + 6.0, cy),
                    Vec2::splat(12.0),
                ),
                Icon::ChevronRight,
                color::muted(),
            );
        }
        right(p, rect.right() - 8.0, cy);
    })
}

fn value(p: &Painter, right: f32, cy: f32, text: &str) -> f32 {
    value_colored(p, right, cy, text, color::muted())
}

fn value_colored(p: &Painter, right: f32, cy: f32, text: &str, fg: Color32) -> f32 {
    let r = p.text(
        Pos2::new(right, cy),
        Align2::RIGHT_CENTER,
        text,
        theme::mono(12.5),
        fg,
    );
    r.left()
}

#[cfg(test)]
mod tests {
    use super::duration;

    #[test]
    fn formats_durations() {
        assert_eq!(duration(42), "42s");
        assert_eq!(duration(187), "3m 07s");
        assert_eq!(duration(3840), "1h 04m");
    }
}
