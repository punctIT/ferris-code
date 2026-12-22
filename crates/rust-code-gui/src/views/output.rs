use eframe::egui::{self, Align2, Pos2, Rect, Sense, Stroke, StrokeKind, Ui, Vec2};

use common::{DiffLine, DiffLineKind};

use crate::ui::text::syntax;
use crate::ui::theme::{self, color};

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
        color::code_bg(),
        Stroke::new(1.0, color::border()),
        StrokeKind::Inside,
    );
    let clip = rect.shrink(1.0).intersect(p.clip_rect());
    paint(&p.with_clip_rect(clip), rect);
}

const LINE: f32 = 21.0;

pub(super) fn diff_box(ui: &mut Ui, lines: &[DiffLine], lang: &str) {
    let height = 12.0 + LINE * lines.len() as f32;
    let spans = syntax::lines(lang, lines.iter().map(|l| l.text.as_str()));
    output_box(ui, height, |p, rect| {
        for (i, line) in lines.iter().enumerate() {
            let top = rect.top() + 6.0 + LINE * i as f32;
            let row =
                Rect::from_min_size(Pos2::new(rect.left(), top), Vec2::new(rect.width(), LINE));
            let (bg, fg, gutter, sign) = match line.kind {
                DiffLineKind::Added => (
                    color::diff_add_bg(),
                    color::diff_add_text(),
                    color::diff_add_gutter(),
                    "",
                ),
                DiffLineKind::Removed => (
                    color::diff_del_bg(),
                    color::diff_del_text(),
                    color::diff_del_gutter(),
                    "",
                ),
                DiffLineKind::Context => (
                    egui::Color32::TRANSPARENT,
                    color::secondary(),
                    color::muted(),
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
            let fade = if line.kind == DiffLineKind::Removed {
                0.7
            } else {
                1.0
            };
            let line_spans = spans.get(i).map_or(&[][..], |s| s);
            let galley = p.layout_job(syntax::line_job(&line.text, line_spans, 12.5, fade));
            let y = row.center().y - galley.size().y / 2.0;
            p.galley(Pos2::new(row.left() + 14.0 + 16.0 + 14.0, y), galley, fg);
        }
    });
}

const CARGO_VERBS: &[&str] = &[
    "Checking",
    "Compiling",
    "Finished",
    "Running",
    "Fresh",
    "Updating",
    "Downloaded",
];

pub(super) fn terminal_box(ui: &mut Ui, lines: &[String]) {
    let height = 16.0 + LINE * lines.len().max(1) as f32;
    output_box(ui, height, |p, rect| {
        for (i, line) in lines.iter().enumerate() {
            let y = rect.top() + 8.0 + LINE * i as f32 + LINE / 2.0;
            terminal_line(p, Pos2::new(rect.left() + 14.0, y), line);
        }
    });
}

pub(super) fn terminal_line(p: &egui::Painter, at: Pos2, line: &str) {
    let trimmed = line.trim_start();
    let verb = CARGO_VERBS.iter().find(|v| trimmed.starts_with(*v));
    let (prefix, prefix_color) = if let Some(v) = verb {
        (
            &line[..line.len() - trimmed.len() + v.len()],
            color::green(),
        )
    } else if trimmed.starts_with("test result:") {
        (
            &line[..line.len() - trimmed.len() + "test result:".len()],
            color::muted(),
        )
    } else if trimmed.starts_with("error") || trimmed.contains("FAILED") {
        (line, color::red())
    } else {
        ("", color::secondary())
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
        color::secondary(),
    );
}
