use eframe::egui::{self, Pos2, Rect, Ui, Vec2};

use common::{FileView, ToolCall, ToolKind, ToolOutput, ToolStatus};

use crate::state::{Action, ToolKey};
use crate::ui::icons::{self, Icon};
use crate::ui::theme::{self, color};
use crate::ui::widgets::{self};
use crate::views::ViewContext;
use crate::views::output::{diff_box, terminal_box};

pub(super) fn tool_call(ui: &mut Ui, cx: &mut ViewContext<'_>, key: ToolKey, call: &ToolCall) {
    let default_open = match &call.output {
        ToolOutput::Diff(lines) => lines.len() <= 14,
        ToolOutput::Terminal(lines) => !lines.is_empty(),
        ToolOutput::None => false,
    };
    let has_body = !matches!(call.output, ToolOutput::None);
    let open = has_body && cx.state.tool_expanded(key, default_open);
    let label = format!("{} {}", call.kind.label(), call.target);

    let resp = widgets::row(ui, 34.0, &label, |p, rect, _| {
        let cy = rect.center().y;
        let mut x = rect.left() + 6.0;
        let chevron = if open {
            Icon::ChevronDown
        } else {
            Icon::ChevronRight
        };
        icons::paint(
            p,
            Rect::from_center_size(Pos2::new(x + 6.0, cy), Vec2::splat(12.0)),
            chevron,
            if has_body {
                color::muted()
            } else {
                color::divider()
            },
        );
        x += 12.0 + 8.0;
        let kind = p.layout_no_wrap(
            call.kind.label().to_owned(),
            theme::medium(13.5),
            color::text(),
        );
        let kind_w = kind.size().x;
        p.galley(Pos2::new(x, cy - kind.size().y / 2.0), kind, color::text());
        x += kind_w + 8.0;

        let right_start = status(p, rect, call, cx.time, cx.state.reduce_motion);
        let target = widgets::truncated(
            p,
            &call.target,
            theme::mono(12.5),
            color::muted(),
            right_start - 8.0 - x,
        );
        p.galley(
            Pos2::new(x, cy - target.size().y / 2.0),
            target,
            color::muted(),
        );
    });
    if resp.clicked() && has_body {
        cx.act(Action::ToggleTool(key));
    }
    if open {
        match &call.output {
            ToolOutput::Diff(lines) => diff_box(ui, lines, &FileView::lang_of(&call.target)),
            ToolOutput::Terminal(lines) => terminal_box(ui, lines),
            ToolOutput::None => {}
        }
    }
}

fn status(p: &egui::Painter, rect: Rect, call: &ToolCall, time: f64, reduce: bool) -> f32 {
    let cy = rect.center().y;
    let right = rect.right() - 8.0;
    match (call.status, call.diff_stats()) {
        (ToolStatus::Running, _) => {
            let g = p.layout_no_wrap("Running".into(), theme::sans(12.5), color::secondary());
            let x = right - g.size().x;
            let gw = g.size();
            p.galley(Pos2::new(x, cy - gw.y / 2.0), g, color::secondary());
            widgets::spinner(p, Pos2::new(x - 10.0, cy), 5.0, time, reduce);
            x - 18.0
        }
        (_, Some((added, removed))) => {
            let mut x = right;
            if removed > 0 {
                let g = p.layout_no_wrap(format!("-{removed}"), theme::mono(12.0), color::red());
                x -= g.size().x;
                let h = g.size().y;
                p.galley(Pos2::new(x, cy - h / 2.0), g, color::red());
                x -= 6.0;
            }
            let g = p.layout_no_wrap(format!("+{added}"), theme::mono(12.0), color::green());
            x -= g.size().x;
            let h = g.size().y;
            p.galley(Pos2::new(x, cy - h / 2.0), g, color::green());
            x
        }
        (status, None) => {
            let (text, fg, icon) = match status {
                ToolStatus::Failed => ("Failed", color::red(), Icon::Close),
                _ => ("Passed", color::green(), Icon::Check),
            };
            if call.kind != ToolKind::Bash && status == ToolStatus::Passed {
                return right;
            }
            let g = p.layout_no_wrap(text.into(), theme::sans(12.5), fg);
            let x = right - g.size().x;
            let h = g.size().y;
            p.galley(Pos2::new(x, cy - h / 2.0), g, fg);
            icons::paint(
                p,
                Rect::from_center_size(Pos2::new(x - 4.0 - 6.5, cy), Vec2::splat(13.0)),
                icon,
                fg,
            );
            x - 4.0 - 13.0
        }
    }
}
