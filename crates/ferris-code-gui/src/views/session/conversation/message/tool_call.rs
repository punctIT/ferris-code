use std::sync::Arc;

use eframe::egui::{
    Align, Color32, CursorIcon, Frame, Galley, Id, Margin, Painter, Rect, Role, Sense, Stroke, Ui,
    Vec2, WidgetInfo, pos2, vec2,
};

use common::{FileView, ToolCall, ToolKind, ToolOutput, ToolStatus};

use crate::state::{Action, PlanId, ToolKey};
use crate::ui::icons::{self, Icon};
use crate::ui::text::selection;
use crate::ui::theme::{self, color};
use crate::ui::widgets;
use crate::views::ViewContext;
use crate::views::session::conversation::cards::page_card::page_card;
use crate::views::session::conversation::cards::plan_card::plan_card;
use crate::views::session::conversation::message::answer_text::answer_text;
use crate::views::shared::content::output::{diff_box, terminal_box, text_box};
use crate::views::shared::content::pictures;

const SHORT_DIFF: usize = 14;
const INSET: i8 = 26;

pub(super) fn tool_call(ui: &mut Ui, cx: &mut ViewContext<'_>, key: ToolKey, call: &ToolCall) {
    if call.kind == ToolKind::Plan {
        let id = PlanId {
            message: key.message,
            block: key.block,
        };
        plan_card(ui, cx, id, call);
        return;
    }
    if call.kind == ToolKind::Show {
        page_card(ui, cx, call);
        return;
    }
    let (has_body, default_open) = match &call.output {
        ToolOutput::None => (false, false),
        ToolOutput::Diff(diff) => (true, diff.lines.len() <= SHORT_DIFF),
        ToolOutput::Terminal(lines) => (!lines.is_empty(), true),
        ToolOutput::Text(lines) => (!lines.is_empty(), call.kind == ToolKind::Ask),
        ToolOutput::Markdown(text) => (!text.is_empty(), false),
        ToolOutput::Picture(_) => (true, true),
    };
    let open = has_body && cx.state.tool_expanded(key, default_open);
    let label = format!("{} {}", call.kind.label(), call.target);

    let mut name = None;
    let row = widgets::row(ui, 34.0, &label, |p, rect, _| {
        let left = chevron(p, rect, has_body, open);
        let kind = plain(p, call.kind.label(), theme::medium(13.5), color::text());
        let after = left + kind.size().x + 8.0;
        put(p, left, rect, kind);

        let mut end = End::of(p, rect);
        status(&mut end, call, cx.time, cx.state.reduce_motion);
        let font = theme::mono(12.5);
        let target = widgets::truncated(p, &call.target, font, color::muted(), end.x - after);
        let size = target.size();
        name = Some(Rect::from_center_size(
            pos2(after + size.x / 2.0, rect.center().y),
            size,
        ));
        put(p, after, rect, target);
    });
    let named = match call.kind {
        ToolKind::Command | ToolKind::Check => "Copy command",
        kind if names_a_file(kind) => "Copy path",
        _ => "Copy text",
    };
    selection::offer(ui, row.rect, named, || call.target.clone());
    let opens = name.filter(|_| names_a_file(call.kind));
    if opens.is_some_and(|name| file_name(ui, row.id, name, &call.target)) {
        cx.act(Action::ShowFile(call.target.clone()));
    } else if row.clicked() && has_body {
        cx.act(Action::ToggleTool(key));
    }
    if open {
        match &call.output {
            ToolOutput::Diff(diff) => diff_box(ui, diff, &FileView::lang_of(&call.target)),
            ToolOutput::Terminal(lines) => {
                let area = terminal_box(ui, Id::unique(("terminal", key)), lines);
                selection::offer(ui, area, "Copy output", || lines.join("\n"));
            }
            ToolOutput::Text(lines) => {
                let area = text_box(ui, lines);
                selection::offer(ui, area, "Copy output", || lines.join("\n"));
            }
            ToolOutput::Markdown(text) => {
                ui.push_id(key, |ui| markdown_box(ui, cx, text));
            }
            ToolOutput::Picture(picture) => {
                let margin = Margin {
                    left: INSET,
                    bottom: 8,
                    ..Margin::ZERO
                };
                Frame::new().outer_margin(margin).show(ui, |ui| {
                    ui.push_id(key, |ui| {
                        if call.kind == ToolKind::Draw {
                            pictures::show_made(ui, cx, picture);
                        } else {
                            pictures::show(ui, cx, &[picture], Align::Min);
                        }
                    });
                });
            }
            ToolOutput::None => {}
        }
    }
}

fn names_a_file(kind: ToolKind) -> bool {
    matches!(kind, ToolKind::Read | ToolKind::Write | ToolKind::Edit)
}

fn file_name(ui: &Ui, row: Id, name: Rect, path: &str) -> bool {
    let resp = ui.interact(
        name.expand2(vec2(3.0, 5.0)),
        row.with("file"),
        Sense::click(),
    );
    resp.widget_info(|| WidgetInfo::labeled(Role::Link, true, format!("Open {path}")));
    if resp.hovered() {
        let line = Stroke::new(1.0, color::muted());
        ui.painter().hline(name.x_range(), name.bottom(), line);
    }
    resp.on_hover_cursor(CursorIcon::PointingHand).clicked()
}

fn markdown_box(ui: &mut Ui, cx: &mut ViewContext<'_>, text: &str) {
    Frame::new()
        .outer_margin(Margin {
            left: INSET,
            bottom: 8,
            ..Margin::ZERO
        })
        .fill(color::code_bg())
        .stroke(Stroke::new(1.0, color::border()))
        .corner_radius(10)
        .inner_margin(Margin::symmetric(18, 16))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            answer_text(ui, cx, text);
        });
}

fn plain(p: &Painter, text: &str, font: eframe::egui::FontId, tint: Color32) -> Arc<Galley> {
    p.layout_no_wrap(text.to_owned(), font, tint)
}

fn put(p: &Painter, left: f32, row: Rect, text: Arc<Galley>) {
    let top = row.center().y - text.size().y / 2.0;
    p.galley(pos2(left, top), text, color::text());
}

fn chevron(p: &Painter, rect: Rect, has_body: bool, open: bool) -> f32 {
    let area = Rect::from_center_size(pos2(rect.left() + 12.0, rect.center().y), Vec2::splat(12.0));
    let icon = if open {
        Icon::ChevronDown
    } else {
        Icon::ChevronRight
    };
    let tint = if has_body {
        color::muted()
    } else {
        color::divider()
    };
    icons::paint(p, area, icon, tint);
    area.right() + 8.0
}

struct End<'a> {
    p: &'a Painter,
    row: Rect,
    x: f32,
}

impl<'a> End<'a> {
    fn of(p: &'a Painter, row: Rect) -> Self {
        let x = row.right() - 8.0;
        Self { p, row, x }
    }

    fn text(&mut self, text: &str, mono: bool, tint: Color32) {
        let font = if mono {
            theme::mono(12.0)
        } else {
            theme::sans(12.5)
        };
        let text = plain(self.p, text, font, tint);
        self.x -= text.size().x;
        put(self.p, self.x, self.row, text);
        self.x -= 8.0;
    }

    fn icon(&mut self, icon: Icon, tint: Color32) {
        let center = pos2(self.x + 4.0 - 6.5, self.row.center().y);
        let area = Rect::from_center_size(center, Vec2::splat(13.0));
        icons::paint(self.p, area, icon, tint);
        self.x = area.left() - 8.0;
    }
}

fn status(end: &mut End<'_>, call: &ToolCall, time: f64, still: bool) {
    let note = call.note.as_deref();
    match call.status {
        ToolStatus::Waiting => end.text("Waiting for you", false, color::yellow()),
        ToolStatus::Running => {
            end.text("Running", false, color::secondary());
            let center = pos2(end.x - 2.0, end.row.center().y);
            widgets::pulse(end.p, center, time, still);
            end.x -= 14.0;
        }
        ToolStatus::Denied => {
            let what = match (note, call.kind) {
                (Some(note), _) => note,
                (None, ToolKind::Ask) => "Not answered",
                (None, _) => "Not allowed",
            };
            end.text(what, false, color::muted());
        }
        ToolStatus::Failed => {
            end.text(note.unwrap_or("Failed"), false, color::red());
            end.icon(Icon::Close, color::red());
        }
        ToolStatus::Passed => passed(end, call, note),
    }
}

fn passed(end: &mut End<'_>, call: &ToolCall, note: Option<&str>) {
    if let Some((added, removed)) = call.diff_stats() {
        if removed > 0 {
            end.text(&format!("-{removed}"), true, color::red());
        }
        end.text(&format!("+{added}"), true, color::green());
    } else if let Some(note) = note {
        end.text(note, false, color::muted());
    } else if matches!(call.kind, ToolKind::Command | ToolKind::Check) {
        end.text("Passed", false, color::green());
        end.icon(Icon::Check, color::green());
    }
}
