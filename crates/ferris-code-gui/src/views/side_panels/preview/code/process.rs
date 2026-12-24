use eframe::egui::{CursorIcon, Rect, ScrollArea, Ui, Vec2, pos2, vec2};

use common::{Process, ProcessStatus};

use crate::state::Action;
use crate::state::store::OpenSession;
use crate::ui::icons::Icon;
use crate::ui::text::selection;
use crate::ui::theme::color;
use crate::ui::widgets::IconButton;
use crate::views::ViewContext;
use crate::views::shared::content::output;
use crate::views::side_panels::details;
use crate::views::side_panels::preview::header;
use crate::views::side_panels::preview::{note, right_text};

pub(in crate::views::side_panels::preview) fn process(
    ui: &mut Ui,
    cx: &mut ViewContext<'_>,
    open: &OpenSession,
    p: &Process,
) {
    let elapsed = details::duration(open.elapsed(p, cx.time));
    let mut stop = false;
    header(ui, Some(Icon::Terminal), &p.command, |ui, rect| {
        let cy = rect.center().y;
        let (text, fg) = match p.status {
            ProcessStatus::Running => (format!("running · {elapsed}"), color::accent_text()),
            ProcessStatus::Exited(0) => (format!("exit 0 · {elapsed}"), color::green()),
            ProcessStatus::Exited(code) => (format!("exit {code} · {elapsed}"), color::red()),
            ProcessStatus::Stopped => (format!("stopped · {elapsed}"), color::muted()),
        };
        let mut right = rect.right() - 8.0;
        if p.status.is_running() {
            let btn = Rect::from_center_size(pos2(right - 13.0, cy), Vec2::splat(26.0));
            let resp = ui
                .put(
                    btn,
                    IconButton::new(Icon::Stop, "Stop")
                        .size(26.0, 14.0)
                        .color(color::red()),
                )
                .on_hover_cursor(CursorIcon::PointingHand);
            stop = resp.clicked();
            right = btn.left() - 8.0;
        }
        right_text(ui, right, cy, &text, fg)
    });
    if stop {
        cx.act(Action::StopProcess(p.id));
    }

    if p.output.is_empty() {
        note(ui, "No output yet.");
        return;
    }
    let row = 21.0;
    ScrollArea::vertical()
        .id_salt(("preview-process", p.id.0))
        .auto_shrink([false, false])
        .stick_to_bottom(true)
        .show(ui, |ui| {
            let zone = ui.make_persistent_id("output");
            selection::zone(ui, zone, |ui| {
                let size = vec2(ui.available_width(), row);
                selection::rows(ui, p.output.len(), size, |ui, i, rect| {
                    let area = rect.with_min_x(rect.left() + 12.0);
                    output::terminal_line(ui, zone.with(i), area, &p.output[i]);
                });
            });
        });
}
