use eframe::egui::{
    self, Align, Layout, Rect, ScrollArea, Sense, Stroke, StrokeKind, Ui, UiBuilder, Vec2, pos2,
    vec2,
};

use crate::ui::text::markdown::Alignment;
use crate::ui::text::markdown::Table;
use crate::ui::theme::color;
use crate::views::ViewContext;
use crate::views::session::conversation::message::answer_text::line::{Look, job, written};

const CELL: Vec2 = vec2(12.0, 8.0);
const NARROWEST: f32 = 72.0;

pub(super) fn table(ui: &mut Ui, cx: &mut ViewContext<'_>, table: &Table) {
    let columns = table.columns.len();
    if columns == 0 {
        return;
    }
    let mut wanted = vec![0.0_f32; columns];
    for (r, row) in table.rows.iter().enumerate() {
        for (cell, wanted) in row.iter().zip(&mut wanted) {
            let (job, _) = job(cell, Look::cell(r == 0));
            let width = ui.painter().layout_job(job).size().x + 1.0;
            *wanted = wanted.max(width.ceil() + CELL.x * 2.0);
        }
    }
    let widths = shared(&wanted, ui.available_width());
    ScrollArea::horizontal()
        .auto_shrink([true, true])
        .show(ui, |ui| rows(ui, cx, table, &widths));
}

fn rows(ui: &mut Ui, cx: &mut ViewContext<'_>, table: &Table, widths: &[f32]) {
    ui.spacing_mut().item_spacing = Vec2::ZERO;
    let total: f32 = widths.iter().sum();
    let start = ui.cursor().min;
    let back = ui.painter().add(egui::Shape::Noop);
    let mut lines = Vec::new();
    let mut header = start.y;
    for (r, row) in table.rows.iter().enumerate() {
        let top = ui.cursor().top();
        let mut bottom = top;
        let mut left = start.x;
        for (c, width) in widths.iter().enumerate() {
            let place = Rect::from_min_size(pos2(left, top), vec2(*width, f32::INFINITY));
            left += width;
            let Some(cell) = row.get(c) else {
                continue;
            };
            let align = match table.columns[c] {
                Alignment::Right => Align::Max,
                Alignment::Center => Align::Center,
                Alignment::Left => Align::Min,
            };
            let builder = UiBuilder::new()
                .id_salt((r, c))
                .max_rect(place.shrink2(vec2(CELL.x, 0.0)))
                .layout(Layout::top_down(align));
            let mut inside = ui.new_child(builder);
            inside.add_space(CELL.y);
            written(&mut inside, cx, cell, Look::cell(r == 0));
            bottom = bottom.max(inside.min_rect().bottom() + CELL.y);
        }
        ui.allocate_rect(
            Rect::from_min_max(pos2(start.x, top), pos2(start.x + total, bottom)),
            Sense::hover(),
        );
        if r == 0 {
            header = bottom;
        } else {
            lines.push(top);
        }
    }
    let whole = Rect::from_min_max(start, pos2(start.x + total, ui.cursor().top()));
    let edge = Stroke::new(1.0, color::border());
    let p = ui.painter();
    p.set(
        back,
        egui::Shape::Vec(vec![
            egui::Shape::rect_filled(whole, 10, color::bg()),
            egui::Shape::rect_filled(
                whole.with_max_y(header),
                egui::CornerRadius {
                    nw: 10,
                    ne: 10,
                    sw: 0,
                    se: 0,
                },
                color::tasks_bg(),
            ),
        ]),
    );
    for y in lines {
        p.hline(whole.x_range(), y, edge);
    }
    p.rect_stroke(whole, 10, edge, StrokeKind::Inside);
}

fn shared(wanted: &[f32], room: f32) -> Vec<f32> {
    let mut widths = wanted.to_vec();
    let mut squeezed: Vec<usize> = (0..wanted.len()).collect();
    let mut left = room;
    loop {
        let share = left / squeezed.len().max(1) as f32;
        let before = squeezed.len();
        squeezed.retain(|&i| {
            let fits = wanted[i] <= share;
            if fits {
                left -= wanted[i];
            }
            !fits
        });
        if squeezed.is_empty() {
            return widths;
        }
        if squeezed.len() == before {
            for i in squeezed {
                widths[i] = share.max(NARROWEST).floor();
            }
            return widths;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn columns_share_the_room() {
        assert_eq!(shared(&[50.0, 80.0], 400.0), [50.0, 80.0]);
        assert_eq!(shared(&[50.0, 900.0, 600.0], 450.0), [50.0, 200.0, 200.0]);
        assert_eq!(shared(&[300.0, 300.0], 100.0), [NARROWEST, NARROWEST]);
    }
}
