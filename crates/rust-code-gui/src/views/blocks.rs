//! Cum arată mesajele: bula utilizatorului, paragrafele, blocurile de cod, uneltele și pașii.

use eframe::egui::{
    self, Align2, CornerRadius, Frame, Label, Margin, Pos2, Rect, ScrollArea, Sense, Stroke,
    StrokeKind, Ui, Vec2, WidgetText,
};

use common::{
    Block, DiffLine, DiffLineKind, Message, Task, TaskState, ToolCall, ToolKind, ToolOutput,
    ToolStatus,
};

use super::Ctx;
use crate::icons::{self, Icon};
use crate::state::{Action, ToolKey};
use crate::text::{inline, syntax};
use crate::theme::{self, color};
use crate::widgets::{self, IconButton};

/// Bula din dreapta, cu mesajul utilizatorului.
pub fn user_message(ui: &mut Ui, msg: &Message) {
    let text = msg.plain_text();
    let full = ui.available_width();
    let max_w = (full * 0.8).floor();
    let galley =
        ui.painter()
            .layout_job(inline::layout(&text, inline::Style::BUBBLE, max_w - 32.0));
    let size = galley.size() + Vec2::new(32.0, 20.0);
    let (row, _) = ui.allocate_exact_size(Vec2::new(full, size.y), Sense::hover());
    let rect = Rect::from_min_size(Pos2::new(row.right() - size.x, row.top()), size);
    ui.painter().rect(
        rect,
        CornerRadius {
            nw: 14,
            ne: 14,
            sw: 14,
            se: 4,
        },
        color::SURFACE,
        Stroke::new(1.0, color::BORDER),
        StrokeKind::Inside,
    );
    ui.painter()
        .galley(rect.min + Vec2::new(16.0, 10.0), galley, color::TEXT);
}

/// Blocurile unui răspuns. Uneltele consecutive stau lipite, ca o listă.
pub fn assistant_message(ui: &mut Ui, cx: &mut Ctx<'_>, session: common::SessionId, msg: &Message) {
    let mut i = 0;
    while i < msg.blocks.len() {
        match &msg.blocks[i] {
            Block::Tool(_) => {
                let start = i;
                while i < msg.blocks.len() && matches!(msg.blocks[i], Block::Tool(_)) {
                    i += 1;
                }
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 2.0;
                    for (index, block) in msg.blocks.iter().enumerate().take(i).skip(start) {
                        if let Block::Tool(call) = block {
                            let key = ToolKey {
                                session,
                                message: msg.id,
                                block: index,
                            };
                            tool_call(ui, cx, key, call);
                        }
                    }
                });
                continue;
            }
            Block::Text(text) => paragraph(ui, text),
            Block::Code { lang, code } => code_block(ui, cx, lang, code),
            Block::Tasks(tasks) => task_list(ui, tasks, cx.time, cx.state.reduce_motion),
        }
        i += 1;
    }
}

pub fn paragraph(ui: &mut Ui, text: &str) {
    if text.is_empty() {
        return;
    }
    let job = inline::layout(text, inline::Style::BODY, ui.available_width());
    ui.add(Label::new(WidgetText::from(job)).selectable(true));
}

fn code_block(ui: &mut Ui, cx: &mut Ctx<'_>, lang: &str, code: &str) {
    Frame::new()
        .fill(color::CODE_BG)
        .stroke(Stroke::new(1.0, color::BORDER))
        .corner_radius(12)
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.spacing_mut().item_spacing.y = 0.0;
            Frame::new()
                .inner_margin(Margin {
                    left: 14,
                    right: 6,
                    top: 4,
                    bottom: 4,
                })
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        let label = if lang.is_empty() { "text" } else { lang };
                        ui.label(
                            egui::RichText::new(label)
                                .font(theme::mono(12.0))
                                .color(color::MUTED),
                        );
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui
                                .add(IconButton::new(Icon::Copy, "Copy code").size(30.0, 15.0))
                                .clicked()
                            {
                                cx.act(Action::Copy(code.to_owned()));
                            }
                        });
                    });
                });
            widgets::divider(ui, 0.0);
            Frame::new()
                .inner_margin(Margin::symmetric(14, 12))
                .show(ui, |ui| {
                    ScrollArea::horizontal()
                        .id_salt(("code", code.len(), lang))
                        .auto_shrink([false, true])
                        .show(ui, |ui| {
                            let job = syntax::highlight(code, lang, 13.0, 1.65);
                            ui.add(Label::new(WidgetText::from(job)).selectable(true).extend());
                        });
                });
        });
}

/// Rândul unei unelte (Write, Bash...) și, dacă e deschis, ce a făcut.
fn tool_call(ui: &mut Ui, cx: &mut Ctx<'_>, key: ToolKey, call: &ToolCall) {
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
                color::MUTED
            } else {
                color::DIVIDER
            },
        );
        x += 12.0 + 8.0;
        let kind = p.layout_no_wrap(
            call.kind.label().to_owned(),
            theme::medium(13.5),
            color::TEXT,
        );
        let kind_w = kind.size().x;
        p.galley(Pos2::new(x, cy - kind.size().y / 2.0), kind, color::TEXT);
        x += kind_w + 8.0;

        let right_start = status(p, rect, call, cx.time, cx.state.reduce_motion);
        let target = widgets::truncated(
            p,
            &call.target,
            theme::mono(12.5),
            color::MUTED,
            right_start - 8.0 - x,
        );
        p.galley(
            Pos2::new(x, cy - target.size().y / 2.0),
            target,
            color::MUTED,
        );
    });
    if resp.clicked() && has_body {
        cx.act(Action::ToggleTool(key));
    }
    if open {
        match &call.output {
            ToolOutput::Diff(lines) => diff_box(ui, lines),
            ToolOutput::Terminal(lines) => terminal_box(ui, lines),
            ToolOutput::None => {}
        }
    }
}

/// Partea din dreapta a rândului: +N pentru fișiere, starea pentru comenzi.
/// Întoarce unde începe (x), ca restul textului să se oprească înainte.
fn status(p: &egui::Painter, rect: Rect, call: &ToolCall, time: f64, reduce: bool) -> f32 {
    let cy = rect.center().y;
    let right = rect.right() - 8.0;
    match (call.status, call.diff_stats()) {
        (ToolStatus::Running, _) => {
            let g = p.layout_no_wrap("Running".into(), theme::sans(12.5), color::SECONDARY);
            let x = right - g.size().x;
            let gw = g.size();
            p.galley(Pos2::new(x, cy - gw.y / 2.0), g, color::SECONDARY);
            widgets::spinner(p, Pos2::new(x - 10.0, cy), 5.0, time, reduce);
            x - 18.0
        }
        (_, Some((added, removed))) => {
            let mut x = right;
            if removed > 0 {
                let g = p.layout_no_wrap(format!("-{removed}"), theme::mono(12.0), color::RED);
                x -= g.size().x;
                let h = g.size().y;
                p.galley(Pos2::new(x, cy - h / 2.0), g, color::RED);
                x -= 6.0;
            }
            let g = p.layout_no_wrap(format!("+{added}"), theme::mono(12.0), color::GREEN);
            x -= g.size().x;
            let h = g.size().y;
            p.galley(Pos2::new(x, cy - h / 2.0), g, color::GREEN);
            x
        }
        (status, None) => {
            let (text, fg, icon) = match status {
                ToolStatus::Failed => ("Failed", color::RED, Icon::Close),
                _ => ("Passed", color::GREEN, Icon::Check),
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

/// Cutia în care stau liniile unui diff sau ale unei comenzi (indentată sub rând).
fn output_box(ui: &mut Ui, height: f32, paint: impl FnOnce(&egui::Painter, Rect)) {
    let (outer, _) = ui.allocate_exact_size(
        Vec2::new(ui.available_width(), height + 8.0),
        Sense::hover(),
    );
    let rect = Rect::from_min_max(
        Pos2::new(outer.left() + 26.0, outer.top()),
        Pos2::new(outer.right(), outer.bottom() - 8.0),
    );
    let p = ui.painter();
    p.rect(
        rect,
        10,
        color::CODE_BG,
        Stroke::new(1.0, color::BORDER),
        StrokeKind::Inside,
    );
    let clip = rect.shrink(1.0).intersect(p.clip_rect());
    paint(&p.with_clip_rect(clip), rect);
}

const LINE: f32 = 21.0;

pub(super) fn diff_box(ui: &mut Ui, lines: &[DiffLine]) {
    let height = 12.0 + LINE * lines.len() as f32;
    output_box(ui, height, |p, rect| {
        for (i, line) in lines.iter().enumerate() {
            let top = rect.top() + 6.0 + LINE * i as f32;
            let row =
                Rect::from_min_size(Pos2::new(rect.left(), top), Vec2::new(rect.width(), LINE));
            let (bg, fg, gutter, sign) = match line.kind {
                DiffLineKind::Added => (
                    color::DIFF_ADD_BG,
                    color::DIFF_ADD_TEXT,
                    color::DIFF_ADD_GUTTER,
                    "",
                ),
                DiffLineKind::Removed => (
                    color::DIFF_DEL_BG,
                    color::DIFF_DEL_TEXT,
                    color::DIFF_DEL_GUTTER,
                    "",
                ),
                DiffLineKind::Context => (
                    egui::Color32::TRANSPARENT,
                    color::SECONDARY,
                    color::MUTED,
                    "",
                ),
            };
            p.rect_filled(row, 0, bg);
            p.text(
                Pos2::new(row.left() + 14.0 + 16.0, row.center().y),
                Align2::RIGHT_CENTER,
                format!("{sign}{}", line.number),
                theme::mono(12.5),
                gutter,
            );
            p.text(
                Pos2::new(row.left() + 14.0 + 16.0 + 14.0, row.center().y),
                Align2::LEFT_CENTER,
                &line.text,
                theme::mono(12.5),
                fg,
            );
        }
    });
}

/// Cuvintele cu care începe o linie de la cargo, colorate în verde.
const CARGO_VERBS: &[&str] = &[
    "Checking",
    "Compiling",
    "Finished",
    "Running",
    "Fresh",
    "Updating",
    "Downloaded",
];

fn terminal_box(ui: &mut Ui, lines: &[String]) {
    let height = 16.0 + LINE * lines.len().max(1) as f32;
    output_box(ui, height, |p, rect| {
        for (i, line) in lines.iter().enumerate() {
            let y = rect.top() + 8.0 + LINE * i as f32 + LINE / 2.0;
            terminal_line(p, Pos2::new(rect.left() + 14.0, y), line);
        }
    });
}

/// O linie de terminal: verbele cargo verzi, erorile roșii. `at`: stânga, la mijlocul liniei.
pub(super) fn terminal_line(p: &egui::Painter, at: Pos2, line: &str) {
    let trimmed = line.trim_start();
    let verb = CARGO_VERBS.iter().find(|v| trimmed.starts_with(*v));
    let (prefix, prefix_color) = if let Some(v) = verb {
        (&line[..line.len() - trimmed.len() + v.len()], color::GREEN)
    } else if trimmed.starts_with("test result:") {
        (
            &line[..line.len() - trimmed.len() + "test result:".len()],
            color::MUTED,
        )
    } else if trimmed.starts_with("error") || trimmed.contains("FAILED") {
        (line, color::RED)
    } else {
        ("", color::SECONDARY)
    };
    let g = p.layout_no_wrap(prefix.to_owned(), theme::mono(12.5), prefix_color);
    let w = g.size().x;
    let h = g.size().y;
    p.galley(Pos2::new(at.x, at.y - h / 2.0), g, prefix_color);
    p.text(
        Pos2::new(at.x + w, at.y),
        Align2::LEFT_CENTER,
        &line[prefix.len()..],
        theme::mono(12.5),
        color::SECONDARY,
    );
}

fn task_list(ui: &mut Ui, tasks: &[Task], time: f64, reduce: bool) {
    Frame::new()
        .fill(color::TASKS_BG)
        .stroke(Stroke::new(1.0, color::BORDER))
        .corner_radius(12)
        .inner_margin(Margin::symmetric(14, 8))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.spacing_mut().item_spacing.y = 0.0;
            for task in tasks {
                let (rect, _) =
                    ui.allocate_exact_size(Vec2::new(ui.available_width(), 30.0), Sense::hover());
                let p = ui.painter();
                let c = Pos2::new(rect.left() + 8.0, rect.center().y);
                let fg = match task.state {
                    TaskState::Done => {
                        widgets::check_badge(p, c, 8.0);
                        color::MUTED
                    }
                    TaskState::Active => {
                        widgets::spinner(p, c, 6.8, time, reduce);
                        color::TEXT
                    }
                    TaskState::Pending => {
                        p.circle_stroke(c, 6.8, Stroke::new(1.5, color::INPUT_BORDER));
                        color::SECONDARY
                    }
                };
                p.text(
                    Pos2::new(rect.left() + 16.0 + 10.0, rect.center().y),
                    Align2::LEFT_CENTER,
                    &task.label,
                    theme::sans(14.0),
                    fg,
                );
            }
        });
}
