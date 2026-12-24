use eframe::egui::{self, Align2, Color32, Pos2, Rect, Sense, Stroke, Ui, Vec2, vec2};

use common::{Diff, DiffLine, DiffLineKind};

use crate::ui::text::{selection, syntax};
use crate::ui::theme::{self, color};
use crate::views::shared::content::output::{LINE, output_box};

pub(in crate::views) fn diff_box(ui: &mut Ui, diff: &Diff, lang: &str) {
    output_box(ui, diff_height(diff), |ui, rect| {
        diff_lines(ui, rect, diff, lang);
    });
}

pub(in crate::views) fn diff_rows(ui: &mut Ui, diff: &Diff, lang: &str) {
    let size = vec2(ui.available_width(), diff_height(diff));
    let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
    diff_lines(ui, rect, diff, lang);
}

fn diff_height(diff: &Diff) -> f32 {
    12.0 + LINE * diff.lines.len() as f32
}

fn diff_lines(ui: &mut Ui, rect: Rect, diff: &Diff, lang: &str) {
    let spans = syntax::lines(lang, diff.lines.iter().map(|l| l.text.as_str()));
    let most = diff.lines.iter().map(|l| l.number).max().unwrap_or(0);
    let digits = ui
        .painter()
        .layout_no_wrap(most.to_string(), theme::mono(12.5), color::muted());
    let code = rect.left() + 14.0 + digits.size().x.max(16.0) + 14.0;
    for (i, line) in diff.lines.iter().enumerate() {
        let top = rect.top() + 6.0 + LINE * i as f32;
        let row = Rect::from_min_size(Pos2::new(rect.left(), top), Vec2::new(rect.width(), LINE));
        if !selection::is_needed(ui, row) {
            continue;
        }
        if line.kind == DiffLineKind::Gap {
            paint_gap(ui.painter(), row, code, line);
            continue;
        }
        let (bg, fg, gutter) = match line.kind {
            DiffLineKind::Added => (
                color::diff_add_bg(),
                color::diff_add_text(),
                color::diff_add_gutter(),
            ),
            DiffLineKind::Removed => (
                color::diff_del_bg(),
                color::diff_del_text(),
                color::diff_del_gutter(),
            ),
            DiffLineKind::Context | DiffLineKind::Gap => {
                (Color32::TRANSPARENT, color::secondary(), color::muted())
            }
        };
        let p = ui.painter();
        p.rect_filled(row, 0, bg);
        p.text(
            Pos2::new(code - 14.0, row.center().y),
            Align2::RIGHT_CENTER,
            line.number,
            theme::mono(12.5),
            gutter,
        );
        let fade = if line.kind == DiffLineKind::Removed {
            0.7
        } else {
            1.0
        };
        let line_spans = spans.get(i).map_or(&[][..], |spans| &spans[..]);
        let galley = p.layout_job(syntax::line_job(&line.text, line_spans, 12.5, fade));
        let y = row.center().y - galley.size().y / 2.0;
        let id = ui.make_persistent_id(("line", i));
        let area = row.with_min_x(code);
        selection::words(ui, id, area, Pos2::new(code, y), galley, fg);
    }
}

fn paint_gap(p: &egui::Painter, row: Rect, code: f32, line: &DiffLine) {
    let stroke = Stroke::new(1.0, color::border());
    let text = if line.text.is_empty() {
        "⋯"
    } else {
        &line.text
    };
    let text = p.layout_no_wrap(text.to_owned(), theme::mono(12.0), color::muted());
    let after = code + text.size().x + 12.0;
    p.hline(after..=row.right(), row.center().y, stroke);
    let top = row.center().y - text.size().y / 2.0;
    p.galley(Pos2::new(code, top), text, color::muted());
}
