//! Panoul de previzualizare, separat de cel cu detalii: arată tab-ul ales în bara de sus.
//!
//! - **Changes**: toate modificările făcute de agent în sesiune, fișier cu fișier;
//! - un **fișier**, întreg, cu liniile schimbate marcate;
//! - **ieșirea unei comenzi** din fundal, care curge cât timp rulează.

use eframe::egui::{
    Align2, Color32, CursorIcon, Rect, Role, ScrollArea, Sense, Ui, Vec2, WidgetInfo, pos2, vec2,
};

use common::{Block, DiffLineKind, FileView, Process, ProcessStatus, ToolCall, ToolOutput};

use super::{Ctx, blocks, details};
use crate::icons::{self, Icon};
use crate::state::{Action, PreviewKind};
use crate::store::OpenSession;
use crate::text::syntax;
use crate::theme::{self, color};
use crate::widgets::{self, IconButton};

const ROW: f32 = 20.0;
const HEADER: f32 = 44.0;

pub fn show(ui: &mut Ui, cx: &mut Ctx<'_>, open: &OpenSession) {
    let Some(tab) = cx.state.preview.active_of(open.summary.id).cloned() else {
        return;
    };
    match &tab.kind {
        PreviewKind::Changes => changes(ui, cx, open),
        PreviewKind::File(path) => file(ui, cx, open, path),
        PreviewKind::Process(id) => match open.process(*id) {
            Some(p) => process(ui, cx, open, p),
            None => note(ui, "This command is no longer listed."),
        },
    }
}

fn note(ui: &mut Ui, text: &str) {
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 40.0), Sense::hover());
    ui.painter().text(
        pos2(rect.left() + 8.0, rect.center().y),
        Align2::LEFT_CENTER,
        text,
        theme::sans(13.5),
        color::NOTE,
    );
}

/// Rândul de sus: iconiță, un titlu mono și, în dreapta, ce desenează `right` (întoarce unde începe).
fn header(ui: &mut Ui, icon: Icon, title: &str, right: impl FnOnce(&mut Ui, Rect) -> f32) {
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), HEADER), Sense::hover());
    let right_start = right(ui, rect);
    let p = ui.painter();
    icons::paint(
        p,
        Rect::from_center_size(
            pos2(rect.left() + 8.0 + 8.0, rect.center().y),
            Vec2::splat(16.0),
        ),
        icon,
        color::MUTED,
    );
    let x = rect.left() + 8.0 + 16.0 + 10.0;
    let g = widgets::truncated(
        p,
        title,
        theme::mono(12.5),
        color::TEXT,
        right_start - 12.0 - x,
    );
    p.galley(pos2(x, rect.center().y - g.size().y / 2.0), g, color::TEXT);
    p.hline(rect.x_range(), rect.bottom() - 0.5, egui_stroke());
}

fn egui_stroke() -> eframe::egui::Stroke {
    eframe::egui::Stroke::new(1.0, color::BORDER)
}

/// Text mono aliniat la dreapta; întoarce unde începe.
fn right_text(ui: &Ui, right: f32, cy: f32, text: &str, fg: Color32) -> f32 {
    ui.painter()
        .text(
            pos2(right, cy),
            Align2::RIGHT_CENTER,
            text,
            theme::mono(12.5),
            fg,
        )
        .left()
}

// ---------- Changes ----------

/// Apelurile de unelte care au schimbat fișiere, în ordinea din conversație.
fn edits(open: &OpenSession) -> Vec<&ToolCall> {
    open.messages
        .iter()
        .flat_map(|m| &m.blocks)
        .filter_map(|b| match b {
            Block::Tool(call) if matches!(call.output, ToolOutput::Diff(_)) => Some(call),
            _ => None,
        })
        .collect()
}

fn changes(ui: &mut Ui, cx: &mut Ctx<'_>, open: &OpenSession) {
    let list = edits(open);
    let (added, removed) = list.iter().fold((0, 0), |(a, r), c| {
        let (ca, cr) = c.diff_stats().unwrap_or_default();
        (a + ca, r + cr)
    });
    let files = open.details.changes.len();
    let title = match files {
        0 => "No files changed yet".to_owned(),
        1 => "1 file changed".to_owned(),
        n => format!("{n} files changed"),
    };
    header(ui, Icon::Diff, &title, |ui, rect| {
        let cy = rect.center().y;
        let x = right_text(
            ui,
            rect.right() - 8.0,
            cy,
            &format!("-{removed}"),
            color::RED,
        );
        right_text(ui, x - 6.0, cy, &format!("+{added}"), color::GREEN)
    });
    if list.is_empty() {
        note(
            ui,
            "Edits the agent makes in this session will show up here.",
        );
        return;
    }
    ScrollArea::vertical()
        .id_salt(("preview-changes", open.summary.id.0))
        .auto_shrink([false, false])
        .show(ui, |ui| {
            ui.add_space(8.0);
            ui.spacing_mut().item_spacing.y = 6.0;
            for call in list {
                let resp = widgets::row(ui, 32.0, &call.target, |p, rect, _| {
                    let cy = rect.center().y;
                    let (a, r) = call.diff_stats().unwrap_or_default();
                    let mut right = rect.right() - 8.0;
                    if r > 0 {
                        right = p
                            .text(
                                pos2(right, cy),
                                Align2::RIGHT_CENTER,
                                format!("-{r}"),
                                theme::mono(12.5),
                                color::RED,
                            )
                            .left()
                            - 6.0;
                    }
                    right = p
                        .text(
                            pos2(right, cy),
                            Align2::RIGHT_CENTER,
                            format!("+{a}"),
                            theme::mono(12.5),
                            color::GREEN,
                        )
                        .left();
                    let kind = p.layout_no_wrap(
                        call.kind.label().to_owned(),
                        theme::medium(13.0),
                        color::TEXT,
                    );
                    let kw = kind.size().x;
                    p.galley(
                        pos2(rect.left() + 8.0, cy - kind.size().y / 2.0),
                        kind,
                        color::TEXT,
                    );
                    let x = rect.left() + 8.0 + kw + 8.0;
                    let g = widgets::truncated(
                        p,
                        &call.target,
                        theme::mono(12.5),
                        color::MUTED,
                        right - 10.0 - x,
                    );
                    p.galley(pos2(x, cy - g.size().y / 2.0), g, color::MUTED);
                });
                if resp.on_hover_text("Open the whole file").clicked() {
                    cx.act(Action::OpenPreview(PreviewKind::File(call.target.clone())));
                }
                if let ToolOutput::Diff(lines) = &call.output {
                    blocks::diff_box(ui, lines);
                }
                ui.add_space(8.0);
            }
        });
}

// ---------- un fișier ----------

fn file(ui: &mut Ui, cx: &Ctx<'_>, open: &OpenSession, path: &str) {
    let loaded = cx.store.file(open.summary.id, path);
    header(ui, Icon::FileCode, path, |ui, rect| {
        let cy = rect.center().y;
        match loaded {
            Some(f) => {
                let count = |k| f.lines.iter().filter(|l| l.kind == k).count();
                let (a, r) = (count(DiffLineKind::Added), count(DiffLineKind::Removed));
                if a + r == 0 {
                    right_text(ui, rect.right() - 8.0, cy, &f.lang, color::MUTED)
                } else {
                    let x = right_text(ui, rect.right() - 8.0, cy, &format!("-{r}"), color::RED);
                    right_text(ui, x - 6.0, cy, &format!("+{a}"), color::GREEN)
                }
            }
            None => rect.right() - 8.0,
        }
    });
    let Some(f) = loaded else {
        let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 48.0), Sense::hover());
        widgets::spinner(
            ui.painter(),
            pos2(rect.left() + 16.0, rect.center().y),
            6.0,
            cx.time,
            cx.state.reduce_motion,
        );
        ui.painter().text(
            pos2(rect.left() + 32.0, rect.center().y),
            Align2::LEFT_CENTER,
            "Loading…",
            theme::sans(13.5),
            color::NOTE,
        );
        ui.ctx().request_repaint();
        return;
    };
    code_view(ui, f);
}

/// Fișierul cu numere de linie, colorat, cu fundal verde / roșu pe liniile schimbate.
fn code_view(ui: &mut Ui, f: &FileView) {
    let char_w = ui
        .painter()
        .layout_no_wrap("0".into(), theme::mono(12.5), color::TEXT)
        .size()
        .x;
    let digits = f
        .lines
        .iter()
        .map(|l| l.number)
        .max()
        .unwrap_or(1)
        .to_string()
        .len() as f32;
    let gutter = 12.0 + digits * char_w + 10.0;
    let sign_w = 16.0;
    let longest = f
        .lines
        .iter()
        .map(|l| l.text.chars().count())
        .max()
        .unwrap_or(0) as f32;
    let content_w = gutter + sign_w + longest * char_w + 24.0;

    ScrollArea::both()
        .id_salt(("preview-file", &f.path))
        .auto_shrink([false, false])
        .show_rows(ui, ROW, f.lines.len(), |ui, range| {
            ui.spacing_mut().item_spacing.y = 0.0;
            let width = ui.available_width().max(content_w);
            for line in &f.lines[range] {
                let (rect, _) = ui.allocate_exact_size(vec2(width, ROW), Sense::hover());
                let p = ui.painter();
                let (bg, gutter_fg, sign) = match line.kind {
                    DiffLineKind::Added => (color::DIFF_ADD_BG, color::DIFF_ADD_GUTTER, "+"),
                    DiffLineKind::Removed => (color::DIFF_DEL_BG, color::DIFF_DEL_GUTTER, "-"),
                    DiffLineKind::Context => (Color32::TRANSPARENT, color::DISABLED, ""),
                };
                p.rect_filled(rect, 0, bg);
                let cy = rect.center().y;
                p.text(
                    pos2(rect.left() + gutter - 10.0, cy),
                    Align2::RIGHT_CENTER,
                    line.number.to_string(),
                    theme::mono(12.5),
                    gutter_fg,
                );
                p.text(
                    pos2(rect.left() + gutter + 2.0, cy),
                    Align2::LEFT_CENTER,
                    sign,
                    theme::mono(12.5),
                    gutter_fg,
                );
                let job = syntax::highlight(&line.text, &f.lang, 12.5, 1.0);
                let g = p.layout_job(job);
                let fg = if line.kind == DiffLineKind::Removed {
                    color::DIFF_DEL_TEXT
                } else {
                    color::CODE_TEXT
                };
                p.galley(
                    pos2(rect.left() + gutter + sign_w, cy - g.size().y / 2.0),
                    g,
                    fg,
                );
            }
        });
}

// ---------- ieșirea unei comenzi ----------

fn process(ui: &mut Ui, cx: &mut Ctx<'_>, open: &OpenSession, p: &Process) {
    let elapsed = details::duration(open.elapsed(p, cx.time));
    let mut stop = false;
    header(ui, Icon::Terminal, &p.command, |ui, rect| {
        let cy = rect.center().y;
        let (text, fg) = match p.status {
            ProcessStatus::Running => (format!("running · {elapsed}"), color::ACCENT_TEXT),
            ProcessStatus::Exited(0) => (format!("exit 0 · {elapsed}"), color::GREEN),
            ProcessStatus::Exited(code) => (format!("exit {code} · {elapsed}"), color::RED),
            ProcessStatus::Stopped => (format!("stopped · {elapsed}"), color::MUTED),
        };
        let mut right = rect.right() - 8.0;
        if p.status.is_running() {
            let btn = Rect::from_center_size(pos2(right - 13.0, cy), Vec2::splat(26.0));
            let resp = ui
                .put(
                    btn,
                    IconButton::new(Icon::Stop, "Stop")
                        .size(26.0, 14.0)
                        .color(color::RED),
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
                blocks::terminal_line(
                    ui.painter(),
                    pos2(rect.left() + 12.0, rect.center().y),
                    line,
                );
            }
        });
}
