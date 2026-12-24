use eframe::egui::{Align2, Id, ScrollArea, Ui, pos2, vec2};

use crate::ui::text::{selection, syntax};
use crate::ui::theme::{self, color};
use crate::views::side_panels::preview::ROW;

const SIZE: f32 = 12.5;

pub(super) fn code<'a, I>(ui: &mut Ui, path: &str, lang: &str, lines: I)
where
    I: Iterator<Item = &'a str> + Clone,
{
    let digit = ui
        .painter()
        .layout_no_wrap("0".into(), theme::mono(SIZE), color::text());
    let digit = digit.size().x;
    let lines_in_order: Vec<&str> = lines.clone().collect();
    let count = lines_in_order.len();
    let gutter = 12.0 + count.max(1).to_string().len() as f32 * digit + 10.0;
    let longest = lines_in_order.iter().map(|line| line.chars().count()).max();
    let whole = gutter + 8.0 + longest.unwrap_or(0) as f32 * digit + 24.0;
    let spans = syntax::lines(lang, lines);

    ScrollArea::both()
        .id_salt(("preview-file", path))
        .auto_shrink([false, false])
        .show(ui, |ui| {
            let zone = Id::unique(("file", path));
            selection::zone(ui, zone, |ui| {
                let size = vec2(ui.available_width().max(whole), ROW);
                selection::rows(ui, count, size, |ui, i, rect| {
                    let middle = rect.center().y;
                    ui.painter().text(
                        pos2(rect.left() + gutter - 10.0, middle),
                        Align2::RIGHT_CENTER,
                        i + 1,
                        theme::mono(SIZE),
                        color::disabled(),
                    );
                    let spans = spans.get(i).map_or(&[][..], |spans| &spans[..]);
                    let line = syntax::line_job(lines_in_order[i], spans, SIZE, 1.0);
                    let line = ui.painter().layout_job(line);
                    let area = rect.with_min_x(rect.left() + gutter + 8.0);
                    let at = pos2(area.left(), middle - line.size().y / 2.0);
                    selection::words(ui, zone.with(i), area, at, line, color::code_text());
                });
            });
        });
}
