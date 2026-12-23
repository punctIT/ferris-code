use eframe::egui::{CursorIcon, Rect, Role, ScrollArea, Sense, Ui, Vec2, WidgetInfo, pos2, vec2};

use common::{Process, ProcessStatus};

use crate::state::Action;
use crate::state::store::OpenSession;
use crate::ui::icons::Icon;
use crate::ui::theme::color;
use crate::ui::widgets::IconButton;
use crate::views::ViewContext;
use crate::views::shared::output;
use crate::views::side_panels::details;
use crate::views::side_panels::preview::{header, note, right_text};

pub(super) fn process(ui: &mut Ui, cx: &mut ViewContext<'_>, open: &OpenSession, p: &Process) {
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
        .show_rows(ui, row, p.output.len(), |ui, range| {
            ui.spacing_mut().item_spacing.y = 0.0;
            for line in &p.output[range] {
                let (rect, resp) =
                    ui.allocate_exact_size(vec2(ui.available_width(), row), Sense::hover());
                resp.widget_info(|| WidgetInfo::labeled(Role::Label, true, line));
                output::terminal_line(
                    ui.painter(),
                    pos2(rect.left() + 12.0, rect.center().y),
                    line,
                );
            }
        });
}
