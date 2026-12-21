//! Panoul cu detalii: mediul, providerii, contextul, comenzile din fundal și fișierele schimbate.
//! Un clic pe o comandă sau pe un fișier îl deschide în previzualizare.

use std::time::Duration;

use eframe::egui::{
    Align2, Color32, CursorIcon, Id, Pos2, Rect, Role, Sense, Ui, Vec2, WidgetInfo,
};

use common::{Process, ProcessStatus};

use super::Ctx;
use crate::icons::{self, Icon};
use crate::state::{Action, PreviewKind};
use crate::store::OpenSession;
use crate::theme::{self, color};
use crate::widgets;

pub const WIDTH: f32 = 300.0;

/// Câte fișiere arătăm înainte de "Show more".
const FIRST_FILES: usize = 6;

pub fn show(ui: &mut Ui, cx: &mut Ctx<'_>, open: &OpenSession) {
    let d = &open.details;
    ui.spacing_mut().item_spacing.y = 0.0;
    ui.add_space(8.0);

    info_row(ui, "Environment", true, |p, right, cy| {
        value(p, right, cy, &d.environment);
    });
    widgets::divider(ui, 8.0);
    info_row(ui, "Providers", true, |p, right, cy| {
        value(
            p,
            right,
            cy,
            &format!("{} connected", d.providers_connected),
        );
    });
    widgets::divider(ui, 8.0);
    info_row(ui, "Context", false, |p, right, cy| {
        let pct = (d.context_used.clamp(0.0, 1.0) * 100.0).round();
        let x = value(p, right, cy, &format!("{pct}%"));
        let bar = Rect::from_min_size(Pos2::new(x - 8.0 - 64.0, cy - 2.0), Vec2::new(64.0, 4.0));
        p.rect_filled(bar, 2, color::BORDER);
        let mut fill = bar;
        fill.set_width(64.0 * d.context_used.clamp(0.0, 1.0));
        p.rect_filled(fill, 2, color::SECONDARY);
    });

    processes(ui, cx, open);

    // Changes
    let count = d.changes.len();
    section_header(
        ui,
        "Changes",
        &match count {
            0 => "none yet".to_owned(),
            1 => "1 file".to_owned(),
            n => format!("{n} files"),
        },
    );

    let show_all_id = Id::unique(("details-show-all", open.summary.id.0));
    let show_all = ui
        .data(|data| data.get_temp::<bool>(show_all_id))
        .unwrap_or(false);
    let shown = if show_all {
        count
    } else {
        count.min(FIRST_FILES)
    };
    for file in &d.changes[..shown] {
        let resp = widgets::row(ui, 36.0, &file.path, |p, rect, _| {
            let cy = rect.center().y;
            icons::paint(
                p,
                Rect::from_center_size(Pos2::new(rect.left() + 8.0 + 7.5, cy), Vec2::splat(15.0)),
                Icon::FileCode,
                color::MUTED,
            );
            let mut right = rect.right() - 8.0;
            if file.removed > 0 {
                right =
                    value_colored(p, right, cy, &format!("-{}", file.removed), color::RED) - 6.0;
            }
            right = value_colored(p, right, cy, &format!("+{}", file.added), color::GREEN);
            let x = rect.left() + 8.0 + 15.0 + 10.0;
            let g = widgets::truncated(
                p,
                &file.path,
                theme::mono(12.5),
                color::TEXT,
                right - 10.0 - x,
            );
            p.galley(Pos2::new(x, cy - g.size().y / 2.0), g, color::TEXT);
        });
        if resp.on_hover_text("Open in preview").clicked() {
            cx.act(Action::OpenPreview(PreviewKind::File(file.path.clone())));
        }
    }
    if count > FIRST_FILES {
        let label = if show_all { "Show less" } else { "Show more" };
        let resp = widgets::row(ui, 36.0, label, |p, rect, _| {
            p.text(
                Pos2::new(rect.left() + 8.0, rect.center().y),
                Align2::LEFT_CENTER,
                label,
                theme::sans(13.5),
                color::SECONDARY,
            );
        });
        if resp.clicked() {
            ui.data_mut(|data| data.insert_temp(show_all_id, !show_all));
        }
    }
}

/// Titlul unei secțiuni, cu o notă în dreapta.
fn section_header(ui: &mut Ui, title: &str, note: &str) {
    ui.add_space(20.0);
    let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 26.0), Sense::hover());
    let p = ui.painter();
    p.text(
        Pos2::new(rect.left() + 8.0, rect.center().y),
        Align2::LEFT_CENTER,
        title,
        theme::medium(14.0),
        color::TEXT,
    );
    p.text(
        Pos2::new(rect.right() - 8.0, rect.center().y),
        Align2::RIGHT_CENTER,
        note,
        theme::mono(12.5),
        color::MUTED,
    );
    ui.add_space(6.0);
}

/// Comenzile din fundal: cele care rulează (cu timpul care curge) și cele terminate.
fn processes(ui: &mut Ui, cx: &mut Ctx<'_>, open: &OpenSession) {
    let list = &open.details.processes;
    let running = list.iter().filter(|p| p.status.is_running()).count();
    let note = match (list.len(), running) {
        (0, _) => "none".to_owned(),
        (_, 0) => "all finished".to_owned(),
        (_, n) => format!("{n} running"),
    };
    section_header(ui, "Processes", &note);
    if list.is_empty() {
        let (rect, _) =
            ui.allocate_exact_size(Vec2::new(ui.available_width(), 22.0), Sense::hover());
        ui.painter().text(
            Pos2::new(rect.left() + 8.0, rect.center().y),
            Align2::LEFT_CENTER,
            "Long-running commands show up here.",
            theme::sans(13.0),
            color::NOTE,
        );
        return;
    }
    for p in list {
        process_row(ui, cx, open, p);
    }
    if running > 0 {
        // timpul din dreapta se schimbă în fiecare secundă
        ui.ctx().request_repaint_after(Duration::from_millis(500));
    }
}

fn process_row(ui: &mut Ui, cx: &mut Ctx<'_>, open: &OpenSession, p: &Process) {
    let (rect, resp) =
        ui.allocate_exact_size(Vec2::new(ui.available_width(), 54.0), Sense::click());
    resp.widget_info(|| WidgetInfo::labeled(Role::Button, true, &p.command));
    let running = p.status.is_running();
    let stop_rect = Rect::from_center_size(
        Pos2::new(rect.right() - 8.0 - 12.0, rect.top() + 18.0),
        Vec2::splat(24.0),
    );
    let stop = running.then(|| {
        let r = ui.interact(stop_rect, resp.id.with("stop"), Sense::click());
        r.widget_info(|| WidgetInfo::labeled(Role::Button, true, "Stop"));
        r
    });
    let stop_hovered = stop.as_ref().is_some_and(|s| s.hovered());
    let hovered = resp.hovered() || stop_hovered;

    let painter = ui.painter();
    if hovered {
        painter.rect_filled(rect, 8, color::SURFACE);
    }
    let line1 = rect.top() + 18.0;
    let line2 = rect.top() + 38.0;
    let glyph = Pos2::new(rect.left() + 8.0 + 7.0, line1);
    match p.status {
        ProcessStatus::Running => {
            widgets::spinner(painter, glyph, 5.5, cx.time, cx.state.reduce_motion);
        }
        ProcessStatus::Exited(0) => widgets::check_badge(painter, glyph, 7.0),
        ProcessStatus::Exited(_) => {
            painter.circle_filled(glyph, 7.0, color::DIFF_DEL_BG);
            icons::paint(
                painter,
                Rect::from_center_size(glyph, Vec2::splat(10.0)),
                Icon::Close,
                color::RED,
            );
        }
        ProcessStatus::Stopped => {
            painter.rect_filled(
                Rect::from_center_size(glyph, Vec2::splat(8.0)),
                2,
                color::MUTED,
            );
        }
    }

    // dreapta: timpul / codul de ieșire, sau butonul Stop la hover
    let elapsed = duration(open.elapsed(p, cx.time));
    let (status, status_color): (String, Color32) = match p.status {
        ProcessStatus::Running => (elapsed, color::MUTED),
        ProcessStatus::Exited(0) => (format!("exit 0 · {elapsed}"), color::GREEN),
        ProcessStatus::Exited(code) => (format!("exit {code} · {elapsed}"), color::RED),
        ProcessStatus::Stopped => (format!("stopped · {elapsed}"), color::MUTED),
    };
    let right_start = if running && hovered {
        if stop_hovered {
            painter.rect_filled(stop_rect, 6, color::SELECTED);
        }
        icons::paint(
            painter,
            stop_rect.shrink(5.0),
            Icon::Stop,
            if stop_hovered {
                color::RED
            } else {
                color::SECONDARY
            },
        );
        stop_rect.left()
    } else {
        value_colored(painter, rect.right() - 8.0, line1, &status, status_color)
    };

    let x = rect.left() + 8.0 + 14.0 + 10.0;
    let cmd = widgets::truncated(
        painter,
        &p.command,
        theme::mono(12.5),
        color::TEXT,
        right_start - 10.0 - x,
    );
    painter.galley(Pos2::new(x, line1 - cmd.size().y / 2.0), cmd, color::TEXT);
    if let Some(last) = p.last_line() {
        let out = widgets::truncated(
            painter,
            last,
            theme::mono(11.5),
            color::MUTED,
            rect.right() - 8.0 - x,
        );
        painter.galley(Pos2::new(x, line2 - out.size().y / 2.0), out, color::MUTED);
    }

    if stop.is_some_and(|s| s.on_hover_text("Stop").clicked()) {
        cx.act(Action::StopProcess(p.id));
    } else if resp
        .on_hover_cursor(CursorIcon::PointingHand)
        .on_hover_text("Show output")
        .clicked()
    {
        cx.act(Action::OpenPreview(PreviewKind::Process(p.id)));
    }
}

/// 42s, 3m 07s, 1h 04m
pub fn duration(secs: u64) -> String {
    match secs {
        0..60 => format!("{secs}s"),
        60..3600 => format!("{}m {:02}s", secs / 60, secs % 60),
        _ => format!("{}h {:02}m", secs / 3600, secs % 3600 / 60),
    }
}

/// Un rând "Nume  >            valoare".
fn info_row(
    ui: &mut Ui,
    label: &str,
    chevron: bool,
    right: impl FnOnce(&eframe::egui::Painter, f32, f32),
) {
    widgets::row(ui, 48.0, label, |p, rect, _| {
        let cy = rect.center().y;
        let g = p.layout_no_wrap(label.to_owned(), theme::sans(14.0), color::TEXT);
        let w = g.size().x;
        p.galley(
            Pos2::new(rect.left() + 8.0, cy - g.size().y / 2.0),
            g,
            color::TEXT,
        );
        if chevron {
            icons::paint(
                p,
                Rect::from_center_size(
                    Pos2::new(rect.left() + 8.0 + w + 6.0 + 6.0, cy),
                    Vec2::splat(12.0),
                ),
                Icon::ChevronRight,
                color::MUTED,
            );
        }
        right(p, rect.right() - 8.0, cy);
    });
}

/// Text mono aliniat la dreapta; întoarce unde începe.
fn value(p: &eframe::egui::Painter, right: f32, cy: f32, text: &str) -> f32 {
    value_colored(p, right, cy, text, color::MUTED)
}

fn value_colored(
    p: &eframe::egui::Painter,
    right: f32,
    cy: f32,
    text: &str,
    fg: eframe::egui::Color32,
) -> f32 {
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
